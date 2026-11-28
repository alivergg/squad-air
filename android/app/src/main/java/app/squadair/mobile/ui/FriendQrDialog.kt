package app.squadair.mobile.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import app.squadair.mobile.R
import app.squadair.mobile.ui.theme.SquadAirDangerRed
import app.squadair.mobile.ui.theme.SquadAirOnPrimary
import app.squadair.mobile.ui.theme.SquadAirPrimary
import app.squadair.mobile.ui.theme.SquadAirSurfaceCard
import app.squadair.mobile.ui.theme.SquadAirSurfaceElevated
import app.squadair.mobile.ui.theme.SquadAirTextMuted
import app.squadair.mobile.ui.theme.SquadAirTextPrimary
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.common.BitMatrix
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import kotlin.math.floor

private fun shortenFriendCode(code: String): String {
    val base = code.substringBefore('#')
    if (base.length <= 22) return base
    return "${base.take(12)}...${base.takeLast(6)}"
}

private fun encodeQrBitMatrix(content: String): BitMatrix? {
    if (content.isBlank()) return null
    return runCatching {
        val hints = mapOf(
            EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M,
            EncodeHintType.MARGIN to 1,
        )
        QRCodeWriter().encode(content, BarcodeFormat.QR_CODE, 0, 0, hints)
    }.getOrNull()
}

@Composable
fun FriendQrDialog(
    myFriendCode: String,
    nickname: String,
    shareUrl: String,
    onShareLink: () -> Unit,
    onDismiss: () -> Unit,
) {
    val qrMatrix = remember(shareUrl) { encodeQrBitMatrix(shareUrl) }
    val shortCode = remember(myFriendCode) { shortenFriendCode(myFriendCode) }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            shape = RoundedCornerShape(24.dp),
            color = SquadAirSurfaceCard,
            tonalElevation = 6.dp,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                modifier = Modifier.padding(24.dp),
            ) {
                Text(
                    text = stringResource(R.string.qr_title),
                    style = MaterialTheme.typography.titleLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = SquadAirTextPrimary,
                )

                Spacer(modifier = Modifier.height(6.dp))

                Text(
                    text = stringResource(R.string.qr_subtitle),
                    style = MaterialTheme.typography.bodySmall,
                    color = SquadAirTextMuted,
                    textAlign = TextAlign.Center,
                )

                Spacer(modifier = Modifier.height(20.dp))

                Box(
                    contentAlignment = Alignment.Center,
                    modifier = Modifier
                        .size(220.dp)
                        .clip(RoundedCornerShape(16.dp))
                        .background(Color.White)
                        .padding(12.dp),
                ) {
                    if (qrMatrix != null) {
                        Canvas(modifier = Modifier.fillMaxSize()) {
                            val cols = qrMatrix.width
                            val rows = qrMatrix.height
                            if (cols > 0 && rows > 0) {
                                val side = minOf(size.width, size.height)
                                val moduleSize = floor(side / maxOf(cols, rows)).coerceAtLeast(1f)
                                val offsetX = floor((size.width - moduleSize * cols) / 2f)
                                val offsetY = floor((size.height - moduleSize * rows) / 2f)

                                for (y in 0 until rows) {
                                    for (x in 0 until cols) {
                                        if (qrMatrix[x, y]) {
                                            drawRect(
                                                color = Color.Black,
                                                topLeft = Offset(
                                                    offsetX + x * moduleSize,
                                                    offsetY + y * moduleSize,
                                                ),
                                                size = Size(moduleSize, moduleSize),
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        Text(
                            text = stringResource(R.string.qr_failed),
                            style = MaterialTheme.typography.bodySmall,
                            color = Color.DarkGray,
                            textAlign = TextAlign.Center,
                        )
                    }
                }

                Spacer(modifier = Modifier.height(16.dp))

                if (nickname.isNotBlank()) {
                    Text(
                        text = nickname.trim(),
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.Medium,
                        color = SquadAirPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(modifier = Modifier.height(6.dp))
                }

                Surface(
                    shape = RoundedCornerShape(10.dp),
                    color = SquadAirSurfaceElevated,
                ) {
                    Text(
                        text = shortCode,
                        style = MaterialTheme.typography.bodySmall.copy(
                            fontFamily = FontFamily.Monospace,
                        ),
                        color = SquadAirTextMuted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                    )
                }

                Spacer(modifier = Modifier.height(20.dp))

                Row(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    AnimatedCopyButton(
                        textToCopy = myFriendCode,
                        label = stringResource(R.string.common_copy_id),
                        tonal = true,
                        modifier = Modifier.weight(1f),
                    )

                    Button(
                        onClick = onShareLink,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = SquadAirSurfaceElevated,
                            contentColor = SquadAirTextPrimary,
                        ),
                        shape = RoundedCornerShape(50),
                        modifier = Modifier.weight(1f),
                    ) {
                        Icon(
                            imageVector = Icons.Default.Share,
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text(text = stringResource(R.string.common_share), maxLines = 1)
                    }
                }

                Spacer(modifier = Modifier.height(12.dp))

                Button(
                    onClick = onDismiss,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = SquadAirPrimary,
                        contentColor = SquadAirOnPrimary,
                    ),
                    shape = RoundedCornerShape(50),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(text = stringResource(R.string.common_close))
                }
            }
        }
    }
}

@Composable
fun AddFriendConfirmDialog(
    friendCode: String,
    suggestedNickname: String,
    errorMessage: String?,
    onConfirm: (optionalName: String) -> Unit,
    onDismiss: () -> Unit,
) {
    var nameInput by remember(friendCode, suggestedNickname) {
        mutableStateOf(suggestedNickname)
    }
    val previewCode = remember(friendCode) { shortenFriendCode(friendCode) }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            shape = RoundedCornerShape(24.dp),
            color = SquadAirSurfaceCard,
            tonalElevation = 6.dp,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.padding(24.dp),
            ) {
                Text(
                    text = stringResource(R.string.friends_add_title),
                    style = MaterialTheme.typography.titleLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = SquadAirTextPrimary,
                )

                Spacer(modifier = Modifier.height(14.dp))

                Text(
                    text = stringResource(R.string.add_friend_id_label),
                    style = MaterialTheme.typography.labelMedium,
                    color = SquadAirTextMuted,
                )

                Spacer(modifier = Modifier.height(6.dp))

                Surface(
                    shape = RoundedCornerShape(12.dp),
                    color = SquadAirSurfaceElevated,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = previewCode,
                        style = MaterialTheme.typography.bodyMedium.copy(
                            fontFamily = FontFamily.Monospace,
                        ),
                        color = SquadAirTextPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                    )
                }

                Spacer(modifier = Modifier.height(16.dp))

                OutlinedTextField(
                    value = nameInput,
                    onValueChange = { nameInput = it },
                    label = { Text(stringResource(R.string.add_friend_nick_label)) },
                    singleLine = true,
                    isError = !errorMessage.isNullOrBlank(),
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedBorderColor = SquadAirPrimary,
                        unfocusedBorderColor = SquadAirTextMuted.copy(alpha = 0.4f),
                        errorBorderColor = SquadAirDangerRed,
                        focusedLabelColor = SquadAirPrimary,
                        unfocusedLabelColor = SquadAirTextMuted,
                        errorLabelColor = SquadAirDangerRed,
                        focusedTextColor = SquadAirTextPrimary,
                        unfocusedTextColor = SquadAirTextPrimary,
                        cursorColor = SquadAirPrimary,
                    ),
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth(),
                )

                if (!errorMessage.isNullOrBlank()) {
                    Spacer(modifier = Modifier.height(8.dp))
                    Text(
                        text = errorMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = SquadAirDangerRed,
                    )
                }

                Spacer(modifier = Modifier.height(22.dp))

                Row(
                    horizontalArrangement = Arrangement.End,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    TextButton(onClick = onDismiss) {
                        Text(
                            text = stringResource(R.string.common_cancel),
                            color = SquadAirTextMuted,
                        )
                    }

                    Spacer(modifier = Modifier.width(8.dp))

                    Button(
                        onClick = { onConfirm(nameInput.trim()) },
                        colors = ButtonDefaults.buttonColors(
                            containerColor = SquadAirPrimary,
                            contentColor = SquadAirOnPrimary,
                        ),
                        shape = RoundedCornerShape(50),
                    ) {
                        Text(text = stringResource(R.string.friends_add_title))
                    }
                }
            }
        }
    }
}

