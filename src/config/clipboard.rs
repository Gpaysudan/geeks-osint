/// Cross-platform clipboard helper supporting Windows, macOS, Linux, and Android/Termux.
pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        // Termux clipboard API if available
        if let Ok(status) = std::process::Command::new("termux-clipboard-set")
            .arg(text)
            .status()
        {
            if status.success() {
                return Ok(());
            }
        }
        return Err(format!("Termux clipboard unavailable. URL: {}", text));
    }

    #[cfg(not(target_os = "android"))]
    {
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text.to_string())) {
            Ok(_) => Ok(()),
            Err(e) => {
                // Linux fallback: wl-copy / xclip / xsel
                #[cfg(target_os = "linux")]
                {
                    for (cmd, args) in [
                        ("wl-copy", vec![]),
                        ("xclip", vec!["-selection", "clipboard"]),
                        ("xsel", vec!["--clipboard", "--input"]),
                    ] {
                        if let Ok(mut child) = std::process::Command::new(cmd)
                            .args(args)
                            .stdin(std::process::Stdio::piped())
                            .spawn()
                        {
                            if let Some(mut stdin) = child.stdin.take() {
                                use std::io::Write;
                                let _ = stdin.write_all(text.as_bytes());
                            }
                            if child.wait().map(|s| s.success()).unwrap_or(false) {
                                return Ok(());
                            }
                        }
                    }
                }
                Err(format!("Clipboard error: {}", e))
            }
        }
    }
}
