# Self-Hosting `squad-rendezvous`

`squad-rendezvous` is a stateless, zero-database Tokio UDP coordinator (`1.8 MiB` native release binary on macOS ARM64). It holds only ephemeral room, presence, short-code, and rate-limit maps in volatile RAM and requires a single UDP port (`3478`).

---

## Option 1: Hardened Docker Compose (Recommended)

The repository includes a hardened [`Dockerfile`](../Dockerfile) and [`docker-compose.yml`](../docker-compose.yml) (`read_only: true`, `cap_drop: ["ALL"]`, `no-new-privileges:true`, `mem_limit: 256m`, `pids_limit: 64`):

```bash
docker compose up -d
```

To enable the opt-in **Tier 3 voice & chat relay** for strict CGNAT peers (video and file transfers remain blocked at the header layer), add `--enable-relay` to the container command:

```yaml
command: ["--bind", "0.0.0.0:3478", "--enable-relay"]
```

---

## Option 2: Standalone Binary

Build from source or download `squad-rendezvous` from [GitHub Releases](https://github.com/alivergg/squad-air/releases/latest):

```bash
cargo build --release --locked -p squad-rendezvous

# Signaling only (default; relay disabled)
./target/release/squad-rendezvous --bind 0.0.0.0:3478

# Signaling + opt-in Tier 3 voice & chat relay
./target/release/squad-rendezvous --bind 0.0.0.0:3478 --enable-relay
```

---

## Firewall & Logging

- **Firewall:** Allow inbound/outbound **UDP `3478`** only. No TCP ports are opened.
- **Logging:** Controlled by `RUST_LOG` (default `squad_rendezvous=info`, stdout/stderr only — zero disk log files). Avoid running `debug` in production if you do not want invalid packet source `IP:port` addresses printed to stdout.

---

## Built-In Limits & TTLs

| Parameter | Value | Source |
| :--- | :--- | :--- |
| Max peers per room | `10` | `crates/squad-proto/src/packet.rs:10` |
| Max active rooms | `4096` | `crates/squad-rendezvous/src/state.rs:16` |
| Room peer heartbeat TTL | `6 s` (reaped every `2 s`) | `crates/squad-rendezvous/src/lib.rs:17,19` |
| Friend presence TTL | `15 s` | `crates/squad-rendezvous/src/state.rs:18` |
| 6-digit short-code TTL | `600 s` | `crates/squad-rendezvous/src/state.rs:20-21` |
| Signaling rate limit | `30 pps` per IP (burst `45`) | `crates/squad-rendezvous/src/state.rs:11-12` |
| Short-code brute-force limit | `5` fails / `60 s` → `60 s` block | `crates/squad-rendezvous/src/state.rs:23-25` |
| Opt-in relay limits (`--enable-relay`) | `<= 320 B` datagram, `150 pps`/peer; blocks video (`0x51..=0x59`) & files (`0x40..=0x43`) | `crates/squad-rendezvous/src/lib.rs:18`, `state.rs:13-14`, `packet.rs:767-784` |

---

## Pointing Clients to Your Server

Open **Settings → Coordinator Server** in SquadAir, select **Custom**, and enter `your-domain.example:3478` (port `:3478` is assumed if omitted). Because `squad://` room links do not embed a server address, all squadmates joining the same room must configure the same coordinator.
