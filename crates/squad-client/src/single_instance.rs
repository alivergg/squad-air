use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
#[cfg(any(windows, unix))]
use std::thread::JoinHandle;

use tokio::sync::Notify;

const SQUAD_SCHEME_PREFIX: &str = "squad://";
const ADD_FRIEND_URL_PREFIX: &str = "https://squadair.app/add-friend#";
const MAX_URI_BYTES: usize = 2048;
const MAX_IPC_MESSAGE_BYTES: usize = 4096;
const ALLOW_MULTIPLE_FLAG: &str = "--allow-multiple";
const ALLOW_MULTIPLE_ENV: &str = "SQUADAIR_ALLOW_MULTI";

struct ActivationState {
    queue: VecDeque<Option<String>>,
    notify: Option<Arc<Notify>>,
}

impl ActivationState {
    fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            notify: None,
        }
    }
}

pub struct SingleInstanceGuard {
    state: Arc<Mutex<ActivationState>>,
    #[cfg(any(windows, unix))]
    stop: Arc<AtomicBool>,
    #[cfg(windows)]
    thread_done: Arc<AtomicBool>,
    #[cfg(any(windows, unix))]
    listener_thread: Mutex<Option<JoinHandle<()>>>,
    #[cfg(unix)]
    socket_path: Option<std::path::PathBuf>,
    #[cfg(windows)]
    mutex_handle: Option<windows_impl::WinHandle>,
}

pub enum AcquireOutcome {
    Primary {
        guard: SingleInstanceGuard,
        initial_uri: Option<String>,
    },
    ForwardedToExisting,
}

impl SingleInstanceGuard {
    fn detached() -> Self {
        Self {
            state: Arc::new(Mutex::new(ActivationState::new())),
            #[cfg(any(windows, unix))]
            stop: Arc::new(AtomicBool::new(true)),
            #[cfg(windows)]
            thread_done: Arc::new(AtomicBool::new(true)),
            #[cfg(any(windows, unix))]
            listener_thread: Mutex::new(None),
            #[cfg(unix)]
            socket_path: None,
            #[cfg(windows)]
            mutex_handle: None,
        }
    }

    pub fn attach_notify(&self, notify: Arc<Notify>) {
        let has_pending = {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.notify = Some(Arc::clone(&notify));
            !guard.queue.is_empty()
        };
        if has_pending {
            notify.notify_one();
        }
    }

    pub fn poll_activation(&self) -> Option<Option<String>> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.queue.pop_front()
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            self.stop.store(true, Ordering::Release);
            if let Some(ref path) = self.socket_path {
                // Wake blocking accept() so the listener thread can exit promptly.
                let _ = std::os::unix::net::UnixStream::connect(path);
            }
            if let Some(handle) = self
                .listener_thread
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
            {
                let _ = handle.join();
            }
            if let Some(ref path) = self.socket_path {
                let _ = std::fs::remove_file(path);
            }
        }

        #[cfg(windows)]
        {
            self.stop.store(true, Ordering::Release);
            if self.mutex_handle.is_some() {
                for _ in 0..20 {
                    if self.thread_done.load(Ordering::Acquire) {
                        break;
                    }
                    windows_impl::wake_pipe();
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
            if let Some(handle) = self
                .listener_thread
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
            {
                let _ = handle.join();
            }
            if let Some(mutex) = self.mutex_handle.take() {
                windows_impl::close_handle(mutex);
            }
        }
    }
}

fn starts_with_ignore_ascii_case(s: &str, prefix: &str) -> bool {
    s.get(..prefix.len())
        .map(|head| head.eq_ignore_ascii_case(prefix))
        .unwrap_or(false)
}

fn sanitize_activation_uri(raw: &str) -> Option<String> {
    let trimmed = raw.trim_matches(|c: char| c.is_whitespace() || c == '"' || c == '\'');
    if trimmed.is_empty() || trimmed.len() > MAX_URI_BYTES || trimmed.chars().any(char::is_control)
    {
        return None;
    }
    if starts_with_ignore_ascii_case(trimmed, SQUAD_SCHEME_PREFIX)
        || starts_with_ignore_ascii_case(trimmed, ADD_FRIEND_URL_PREFIX)
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

pub fn extract_activation_uri(args: &[String]) -> Option<String> {
    args.iter()
        .skip(1)
        .find_map(|arg| sanitize_activation_uri(arg))
}

fn allow_multiple_requested(args: &[String]) -> bool {
    let flag_set = args.iter().skip(1).any(|a| a == ALLOW_MULTIPLE_FLAG);
    let env_set = std::env::var(ALLOW_MULTIPLE_ENV).ok().as_deref() == Some("1");
    flag_set || env_set
}

fn format_ipc_command(uri: Option<&str>) -> String {
    match uri {
        Some(uri) => format!("OPEN_URI:{uri}\n"),
        None => "SHOW\n".to_string(),
    }
}

fn parse_ipc_command(raw: &str) -> Option<Option<String>> {
    if raw.len() > MAX_IPC_MESSAGE_BYTES {
        return None;
    }
    let line = raw.split('\n').next()?.trim_end_matches('\r');
    if line == "SHOW" {
        return Some(None);
    }
    if let Some(rest) = line.strip_prefix("OPEN_URI:") {
        let synthetic_args = [String::new(), rest.to_string()];
        let uri = extract_activation_uri(&synthetic_args)?;
        return Some(Some(uri));
    }
    None
}

#[cfg(any(windows, unix))]
fn push_activation(state: &Mutex<ActivationState>, uri: Option<String>) {
    let notify = {
        let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
        guard.queue.push_back(uri);
        guard.notify.clone()
    };
    if let Some(notify) = notify {
        notify.notify_one();
    }
}

pub fn acquire_or_forward(args: &[String]) -> AcquireOutcome {
    if allow_multiple_requested(args) {
        return AcquireOutcome::Primary {
            guard: SingleInstanceGuard::detached(),
            initial_uri: extract_activation_uri(args),
        };
    }

    #[cfg(windows)]
    {
        windows_impl::acquire_or_forward(args)
    }

    #[cfg(unix)]
    {
        let socket_path = unix_impl::default_socket_path();
        unix_impl::acquire_at_unix_path(args, socket_path)
    }

    #[cfg(not(any(windows, unix)))]
    {
        AcquireOutcome::Primary {
            guard: SingleInstanceGuard::detached(),
            initial_uri: extract_activation_uri(args),
        }
    }
}

#[cfg(windows)]
pub fn restore_and_focus_raw_window(raw: iced::window::raw_window_handle::RawWindowHandle) {
    if let iced::window::raw_window_handle::RawWindowHandle::Win32(handle) = raw {
        windows_impl::restore_and_focus_hwnd(handle.hwnd.get());
    }
}

#[cfg(not(windows))]
pub fn restore_and_focus_raw_window(_raw: iced::window::raw_window_handle::RawWindowHandle) {}

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use super::{
        extract_activation_uri, format_ipc_command, parse_ipc_command, push_activation,
        AcquireOutcome, ActivationState, SingleInstanceGuard, MAX_IPC_MESSAGE_BYTES,
    };

    type Handle = *mut c_void;
    type Hwnd = isize;
    type Bool = i32;
    type Dword = u32;
    type Lpcwstr = *const u16;
    type Lpcvoid = *const c_void;
    type Lpvoid = *mut c_void;

    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    const ERROR_ALREADY_EXISTS: Dword = 183;
    const ERROR_PIPE_CONNECTED: Dword = 535;

    const PIPE_ACCESS_INBOUND: Dword = 0x0000_0001;
    const PIPE_TYPE_BYTE: Dword = 0x0000_0000;
    const PIPE_READMODE_BYTE: Dword = 0x0000_0000;
    const PIPE_WAIT: Dword = 0x0000_0000;
    const PIPE_REJECT_REMOTE_CLIENTS: Dword = 0x0000_0008;
    const PIPE_UNLIMITED_INSTANCES: Dword = 255;

    const GENERIC_WRITE: Dword = 0x4000_0000;
    const OPEN_EXISTING: Dword = 3;
    const FILE_ATTRIBUTE_NORMAL: Dword = 0x0000_0080;

    const SW_RESTORE: i32 = 9;

    const MUTEX_NAME: &str = r"Local\SquadAir.SingleInstance.Mutex";
    const PIPE_NAME: &str = r"\\.\pipe\SquadAir.SingleInstance.Pipe";

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            lp_mutex_attributes: *mut c_void,
            b_initial_owner: Bool,
            lp_name: Lpcwstr,
        ) -> Handle;
        fn GetLastError() -> Dword;
        fn CloseHandle(h_object: Handle) -> Bool;
        fn CreateNamedPipeW(
            lp_name: Lpcwstr,
            dw_open_mode: Dword,
            dw_pipe_mode: Dword,
            n_max_instances: Dword,
            n_out_buffer_size: Dword,
            n_in_buffer_size: Dword,
            n_default_time_out: Dword,
            lp_security_attributes: *mut c_void,
        ) -> Handle;
        fn ConnectNamedPipe(h_named_pipe: Handle, lp_overlapped: *mut c_void) -> Bool;
        fn DisconnectNamedPipe(h_named_pipe: Handle) -> Bool;
        fn CreateFileW(
            lp_file_name: Lpcwstr,
            dw_desired_access: Dword,
            dw_share_mode: Dword,
            lp_security_attributes: *mut c_void,
            dw_creation_disposition: Dword,
            dw_flags_and_attributes: Dword,
            h_template_file: Handle,
        ) -> Handle;
        fn ReadFile(
            h_file: Handle,
            lp_buffer: Lpvoid,
            n_number_of_bytes_to_read: Dword,
            lp_number_of_bytes_read: *mut Dword,
            lp_overlapped: *mut c_void,
        ) -> Bool;
        fn WriteFile(
            h_file: Handle,
            lp_buffer: Lpcvoid,
            n_number_of_bytes_to_write: Dword,
            lp_number_of_bytes_written: *mut Dword,
            lp_overlapped: *mut c_void,
        ) -> Bool;
        fn FlushFileBuffers(h_file: Handle) -> Bool;
    }

    #[link(name = "user32")]
    extern "system" {
        fn IsIconic(hwnd: Hwnd) -> Bool;
        fn ShowWindow(hwnd: Hwnd, cmd_show: i32) -> Bool;
        fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    }

    pub(super) struct WinHandle(Handle);

    // The mutex handle is created with bInitialOwner = 0 and only closed in Drop.
    unsafe impl Send for WinHandle {}
    unsafe impl Sync for WinHandle {}

    pub(super) fn close_handle(handle: WinHandle) {
        if !handle.0.is_null() && handle.0 != INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(handle.0);
            }
        }
    }

    pub(super) fn restore_and_focus_hwnd(hwnd: Hwnd) {
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub(super) fn wake_pipe() {
        let pipe_name = to_wide(PIPE_NAME);
        let pipe = unsafe {
            CreateFileW(
                pipe_name.as_ptr(),
                GENERIC_WRITE,
                0,
                ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                ptr::null_mut(),
            )
        };
        if pipe != INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(pipe);
            }
        }
    }

    fn write_pipe_all(pipe: Handle, mut data: &[u8]) -> bool {
        while !data.is_empty() {
            let mut written: Dword = 0;
            let ok = unsafe {
                WriteFile(
                    pipe,
                    data.as_ptr() as Lpcvoid,
                    data.len() as Dword,
                    &mut written,
                    ptr::null_mut(),
                )
            };
            if ok == 0 || written == 0 {
                return false;
            }
            data = &data[written as usize..];
        }
        true
    }

    fn forward_to_pipe(payload: &str) {
        let pipe_name = to_wide(PIPE_NAME);
        for attempt in 0..10 {
            let pipe = unsafe {
                CreateFileW(
                    pipe_name.as_ptr(),
                    GENERIC_WRITE,
                    0,
                    ptr::null_mut(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    ptr::null_mut(),
                )
            };
            if pipe != INVALID_HANDLE_VALUE {
                let _ = write_pipe_all(pipe, payload.as_bytes());
                unsafe {
                    FlushFileBuffers(pipe);
                    CloseHandle(pipe);
                }
                return;
            }
            if attempt + 1 < 10 {
                thread::sleep(Duration::from_millis(30));
            }
        }
    }

    fn read_pipe_message(pipe: Handle) -> String {
        let mut buf = Vec::with_capacity(256);
        let mut chunk = [0u8; 512];
        while buf.len() < MAX_IPC_MESSAGE_BYTES {
            let remaining = (MAX_IPC_MESSAGE_BYTES - buf.len()).min(chunk.len()) as Dword;
            let mut read: Dword = 0;
            let ok = unsafe {
                ReadFile(
                    pipe,
                    chunk.as_mut_ptr() as Lpvoid,
                    remaining,
                    &mut read,
                    ptr::null_mut(),
                )
            };
            if ok == 0 || read == 0 {
                break;
            }
            let slice = &chunk[..read as usize];
            buf.extend_from_slice(slice);
            if slice.contains(&b'\n') {
                break;
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn run_pipe_server(
        state: Arc<Mutex<ActivationState>>,
        stop: Arc<AtomicBool>,
        thread_done: Arc<AtomicBool>,
    ) {
        let pipe_name = to_wide(PIPE_NAME);
        while !stop.load(Ordering::Acquire) {
            let pipe = unsafe {
                CreateNamedPipeW(
                    pipe_name.as_ptr(),
                    PIPE_ACCESS_INBOUND,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                    PIPE_UNLIMITED_INSTANCES,
                    0,
                    MAX_IPC_MESSAGE_BYTES as Dword,
                    0,
                    ptr::null_mut(),
                )
            };
            if pipe == INVALID_HANDLE_VALUE {
                if stop.load(Ordering::Acquire) {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
                continue;
            }

            let connected = unsafe {
                let ok = ConnectNamedPipe(pipe, ptr::null_mut());
                ok != 0 || GetLastError() == ERROR_PIPE_CONNECTED
            };

            if stop.load(Ordering::Acquire) {
                unsafe {
                    if connected {
                        DisconnectNamedPipe(pipe);
                    }
                    CloseHandle(pipe);
                }
                break;
            }

            if connected {
                let msg = read_pipe_message(pipe);
                if let Some(cmd) = parse_ipc_command(&msg) {
                    push_activation(&state, cmd);
                }
                unsafe {
                    DisconnectNamedPipe(pipe);
                }
            }

            unsafe {
                CloseHandle(pipe);
            }
        }
        thread_done.store(true, Ordering::Release);
    }

    pub(super) fn acquire_or_forward(args: &[String]) -> AcquireOutcome {
        let initial_uri = extract_activation_uri(args);
        let mutex_name = to_wide(MUTEX_NAME);

        let mutex = unsafe { CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr()) };
        if mutex.is_null() {
            return AcquireOutcome::Primary {
                guard: SingleInstanceGuard::detached(),
                initial_uri,
            };
        }

        let last_err = unsafe { GetLastError() };
        if last_err == ERROR_ALREADY_EXISTS {
            unsafe {
                CloseHandle(mutex);
            }
            let payload = format_ipc_command(initial_uri.as_deref());
            forward_to_pipe(&payload);
            return AcquireOutcome::ForwardedToExisting;
        }

        let state = Arc::new(Mutex::new(ActivationState::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let thread_done = Arc::new(AtomicBool::new(false));

        let state_bg = Arc::clone(&state);
        let stop_bg = Arc::clone(&stop);
        let done_bg = Arc::clone(&thread_done);

        let listener_thread = thread::Builder::new()
            .name("squad-single-instance".to_string())
            .spawn(move || run_pipe_server(state_bg, stop_bg, done_bg))
            .ok();

        if listener_thread.is_none() {
            thread_done.store(true, Ordering::Release);
        }

        AcquireOutcome::Primary {
            guard: SingleInstanceGuard {
                state,
                stop,
                thread_done,
                listener_thread: Mutex::new(listener_thread),
                mutex_handle: Some(WinHandle(mutex)),
            },
            initial_uri,
        }
    }
}

#[cfg(unix)]
mod unix_impl {
    use std::io::{ErrorKind, Read, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use super::{
        extract_activation_uri, format_ipc_command, parse_ipc_command, push_activation,
        AcquireOutcome, ActivationState, SingleInstanceGuard, MAX_IPC_MESSAGE_BYTES,
    };

    pub(super) fn default_socket_path() -> PathBuf {
        let base = dirs::runtime_dir()
            .or_else(dirs::cache_dir)
            .unwrap_or_else(std::env::temp_dir);
        let candidate = base.join("squad-air").join("instance.sock");
        // Keep well below macOS 104-byte sockaddr_un::sun_path limit.
        if candidate.as_os_str().len() >= 96 {
            let user = std::env::var("USER")
                .unwrap_or_else(|_| "user".to_string())
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .take(16)
                .collect::<String>();
            PathBuf::from(format!("/tmp/squadair-{user}.sock"))
        } else {
            candidate
        }
    }

    fn send_command(mut stream: UnixStream, payload: &str) {
        let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
        let _ = stream.write_all(payload.as_bytes());
        let _ = stream.flush();
    }

    fn read_limited_line(stream: UnixStream) -> String {
        let mut limited = stream.take(MAX_IPC_MESSAGE_BYTES as u64);
        let mut buf = Vec::with_capacity(256);
        let mut chunk = [0u8; 512];
        while buf.len() < MAX_IPC_MESSAGE_BYTES {
            match limited.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if chunk[..n].contains(&b'\n') {
                        break;
                    }
                }
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn run_unix_listener(
        listener: UnixListener,
        state: Arc<Mutex<ActivationState>>,
        stop: Arc<AtomicBool>,
    ) {
        for incoming in listener.incoming() {
            if stop.load(Ordering::Acquire) {
                break;
            }
            let stream = match incoming {
                Ok(stream) => stream,
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(_) => break,
            };
            if stop.load(Ordering::Acquire) {
                break;
            }
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let msg = read_limited_line(stream);
            if let Some(cmd) = parse_ipc_command(&msg) {
                push_activation(&state, cmd);
            }
        }
    }

    fn try_forward_retry(socket_path: &Path, payload: &str) -> bool {
        for attempt in 0..5 {
            if let Ok(stream) = UnixStream::connect(socket_path) {
                send_command(stream, payload);
                return true;
            }
            if attempt + 1 < 5 {
                thread::sleep(Duration::from_millis(20));
            }
        }
        false
    }

    pub(super) fn acquire_at_unix_path(args: &[String], socket_path: PathBuf) -> AcquireOutcome {
        let initial_uri = extract_activation_uri(args);
        let payload = format_ipc_command(initial_uri.as_deref());

        if let Some(parent) = socket_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        match UnixStream::connect(&socket_path) {
            Ok(stream) => {
                send_command(stream, &payload);
                return AcquireOutcome::ForwardedToExisting;
            }
            Err(err)
                if matches!(
                    err.kind(),
                    ErrorKind::ConnectionRefused | ErrorKind::NotFound
                ) =>
            {
                if err.kind() == ErrorKind::ConnectionRefused || socket_path.exists() {
                    let _ = std::fs::remove_file(&socket_path);
                }
            }
            Err(_) => {
                return AcquireOutcome::Primary {
                    guard: SingleInstanceGuard::detached(),
                    initial_uri,
                };
            }
        }

        let listener = match UnixListener::bind(&socket_path) {
            Ok(listener) => listener,
            Err(err) if err.kind() == ErrorKind::AddrInUse => {
                if try_forward_retry(&socket_path, &payload) {
                    return AcquireOutcome::ForwardedToExisting;
                }
                return AcquireOutcome::Primary {
                    guard: SingleInstanceGuard::detached(),
                    initial_uri,
                };
            }
            Err(_) => {
                return AcquireOutcome::Primary {
                    guard: SingleInstanceGuard::detached(),
                    initial_uri,
                };
            }
        };

        let _ = std::fs::set_permissions(&socket_path, std::fs::Permissions::from_mode(0o600));

        let state = Arc::new(Mutex::new(ActivationState::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let state_bg = Arc::clone(&state);
        let stop_bg = Arc::clone(&stop);

        let listener_thread = thread::Builder::new()
            .name("squad-single-instance".to_string())
            .spawn(move || run_unix_listener(listener, state_bg, stop_bg))
            .ok();

        AcquireOutcome::Primary {
            guard: SingleInstanceGuard {
                state,
                stop,
                listener_thread: Mutex::new(listener_thread),
                socket_path: Some(socket_path),
            },
            initial_uri,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_activation_uri_recognizes_squad_and_friend_links() {
        let squad_args = vec![
            "squad-client".to_string(),
            "--minimized".to_string(),
            "  \"SQUAD://join/room-42\"  ".to_string(),
            "squad://ignored-second".to_string(),
        ];
        assert_eq!(
            extract_activation_uri(&squad_args).as_deref(),
            Some("SQUAD://join/room-42")
        );

        let friend_args = vec![
            "squad-client".to_string(),
            "'HTTPS://SQUADAIR.APP/ADD-FRIEND#AbC123'".to_string(),
        ];
        assert_eq!(
            extract_activation_uri(&friend_args).as_deref(),
            Some("HTTPS://SQUADAIR.APP/ADD-FRIEND#AbC123")
        );

        let argv0_only = vec!["squad://not-an-arg".to_string()];
        assert_eq!(extract_activation_uri(&argv0_only), None);

        let unrelated = vec![
            "squad-client".to_string(),
            "https://squadair.app/other".to_string(),
            "https://example.com".to_string(),
        ];
        assert_eq!(extract_activation_uri(&unrelated), None);

        let oversized_uri = format!("squad://{}", "a".repeat(MAX_URI_BYTES));
        let oversized_args = vec!["squad-client".to_string(), oversized_uri];
        assert_eq!(extract_activation_uri(&oversized_args), None);
    }

    #[test]
    fn parse_ipc_command_roundtrip() {
        let show_wire = format_ipc_command(None);
        assert_eq!(show_wire, "SHOW\n");
        assert_eq!(parse_ipc_command(&show_wire), Some(None));
        assert_eq!(parse_ipc_command("SHOW\r\n"), Some(None));

        let squad_uri = "squad://channel/99";
        let squad_wire = format_ipc_command(Some(squad_uri));
        assert_eq!(squad_wire, "OPEN_URI:squad://channel/99\n");
        assert_eq!(
            parse_ipc_command(&squad_wire),
            Some(Some(squad_uri.to_string()))
        );

        let friend_uri = "https://squadair.app/add-friend#token-xyz";
        let friend_wire = format_ipc_command(Some(friend_uri));
        assert_eq!(
            parse_ipc_command(&friend_wire),
            Some(Some(friend_uri.to_string()))
        );

        assert_eq!(parse_ipc_command("OPEN_URI:https://evil.example/x\n"), None);
        assert_eq!(parse_ipc_command(""), None);
        assert_eq!(parse_ipc_command("UNKNOWN\n"), None);
    }

    #[cfg(unix)]
    #[test]
    fn unix_socket_forwards_show_and_uri_to_primary() {
        use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

        let nonce = (SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            % 1_000_000) as u64;
        let sock_path =
            std::path::PathBuf::from(format!("/tmp/sqsi-{}-{nonce}.sock", std::process::id()));
        let _ = std::fs::remove_file(&sock_path);

        let primary_args = vec!["squad-client".to_string()];
        let guard = match unix_impl::acquire_at_unix_path(&primary_args, sock_path.clone()) {
            AcquireOutcome::Primary { guard, initial_uri } => {
                assert_eq!(initial_uri, None);
                guard
            }
            AcquireOutcome::ForwardedToExisting => panic!("expected primary acquisition"),
        };

        let notify = Arc::new(Notify::new());
        guard.attach_notify(Arc::clone(&notify));

        let wait_event = |g: &SingleInstanceGuard| -> Option<Option<String>> {
            let deadline = Instant::now() + Duration::from_secs(2);
            while Instant::now() < deadline {
                if let Some(ev) = g.poll_activation() {
                    return Some(ev);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            None
        };

        let show_outcome = unix_impl::acquire_at_unix_path(&primary_args, sock_path.clone());
        assert!(matches!(show_outcome, AcquireOutcome::ForwardedToExisting));
        assert_eq!(wait_event(&guard), Some(None));

        let uri_args = vec![
            "squad-client".to_string(),
            "squad://join/test-room".to_string(),
        ];
        let uri_outcome = unix_impl::acquire_at_unix_path(&uri_args, sock_path.clone());
        assert!(matches!(uri_outcome, AcquireOutcome::ForwardedToExisting));
        assert_eq!(
            wait_event(&guard),
            Some(Some("squad://join/test-room".to_string()))
        );

        drop(guard);
        assert!(!sock_path.exists());
    }
}
