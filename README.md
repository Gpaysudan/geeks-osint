# ◈ Geeks OSINT v2.0.0

أداة OSINT احترافية تعمل أوفلاين وتجمع بين:
- واجهة طرفية تفاعلية بأسلوب `msfconsole` (الوضع الافتراضي).
- واجهة TUI كاملة (`geeks-osint tui`).
- 8 وحدات فحص متخصصة (`email`, `domain`, `headers`, `url`, `username`, `password`, `file`, `phone`) مع دعم `--json` و`--output`.

> **Disclaimer:** For authorized security research and education only.

## Console Usage
```bash
geeks-osint
geeks-osint > show modules
geeks-osint > use email
geeks-osint(email) > set target test@example.com
geeks-osint(email) > run
```

## CLI Modules & Existing Commands
```bash
geeks-osint tui
geeks-osint search sherlock
geeks-osint update
geeks-osint open shodan
geeks-osint favorites
geeks-osint email test@example.com --json --output report.json
geeks-osint domain example.com
geeks-osint headers example.com
geeks-osint url https://example.com
geeks-osint username octocat
geeks-osint password
geeks-osint file ./sample.jpg
geeks-osint phone +249912345678
```

## Screenshots
> Placeholder: Add terminal console and TUI screenshots under `docs/screenshots/`.

---

## 🌐 دعم جميع الأنظمة / Cross-Platform Support

| النظام / البيئة | الحالة | ملاحظات التشغيل |
|---|---|---|
| **Windows (CMD / PowerShell)** | مدعوم | نفّذ `scripts\build_windows.cmd` أو `cargo build --release` |
| **Linux (X11 / Wayland)** | مدعوم | دعم تلقائي للحافظة عبر `arboard` مع بديل `wl-copy`/`xclip`/`xsel` |
| **macOS** | مدعوم | يدعم `console` و `tui` وجميع الوحدات |
| **Android / Termux** | مدعوم | استخدم `bash scripts/install_termux.sh` (يدعم `termux-clipboard-set`) |
