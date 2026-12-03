package app.squadair.mobile.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.squadair.mobile.R
import app.squadair.mobile.core.AppUpdater
import app.squadair.mobile.core.UpdateState
import app.squadair.mobile.ui.theme.SquadAirDangerRed
import app.squadair.mobile.ui.theme.SquadAirRelayYellow
import app.squadair.mobile.ui.theme.SquadAirSpeakingGreen
import app.squadair.mobile.ui.theme.SquadAirTextMuted
import app.squadair.mobile.ui.theme.SquadAirTextPrimary

@Composable
fun UpdateSignatureMismatchSection(
    state: UpdateState.SignatureMismatch,
    onDismiss: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(
            text = stringResource(R.string.update_sig_mismatch_title, state.release.tagName),
            color = SquadAirRelayYellow,
            fontSize = 14.sp,
            fontWeight = FontWeight.SemiBold,
        )
        Text(
            text = stringResource(R.string.update_sig_mismatch_body),
            color = SquadAirTextPrimary,
            fontSize = 12.sp,
        )
        Text(
            text = stringResource(R.string.update_sig_mismatch_data_warning),
            color = SquadAirDangerRed,
            fontSize = 12.sp,
        )
        val savedName = state.exportedDownloadsFileName
        if (savedName != null) {
            Text(
                text = stringResource(R.string.update_sig_mismatch_saved_downloads, savedName),
                color = SquadAirSpeakingGreen,
                fontSize = 12.sp,
            )
        } else {
            Text(
                text = stringResource(R.string.update_sig_mismatch_release_hint),
                color = SquadAirTextMuted,
                fontSize = 12.sp,
            )
        }
        Button(
            onClick = { AppUpdater.launchUninstall(context) },
            colors = ButtonDefaults.buttonColors(
                containerColor = MaterialTheme.colorScheme.error,
                contentColor = MaterialTheme.colorScheme.onError,
            ),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.update_sig_mismatch_uninstall_btn))
        }
        FilledTonalButton(
            onClick = { AppUpdater.openReleasePage(context, state.release) },
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.update_sig_mismatch_open_release_btn))
        }
        if (onDismiss != null) {
            TextButton(
                onClick = onDismiss,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.common_later), color = SquadAirTextMuted)
            }
        }
    }
}
