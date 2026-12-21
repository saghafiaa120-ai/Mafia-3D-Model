# Night Frequency

بازی تیراندازی اول‌شخص آفلاین برای ویندوز ۶۴ بیتی. فایل فشرده را استخراج و **NightFrequency.exe** را اجرا کنید. در منوی اصلی **Open campaign** و سپس **Deploy Midnight** را انتخاب کنید. زبان داخل بازی انگلیسی است.

| کلید | عملکرد |
|---|---|
| WASD و ماوس | حرکت و نگاه |
| Shift / Space | دویدن / پرش |
| C یا Ctrl | خم شدن؛ هنگام دویدن به جلو، سر خوردن |
| کلیک چپ / نگه‌داشتن کلیک راست | شلیک / نشانه‌گیری |
| 1، 2، 3 / R | انتخاب سلاح / تعویض خشاب |
| H | استفاده از بستهٔ درمانی هنگام آسیب‌دیدگی |
| M | نمایش نقشه تا وقتی کلید را نگه دارید |
| E | کنار هدف نگه دارید تا عملیات کامل شود |
| Esc / F2 | توقف بازی / تنظیمات حین مأموریت |

در اسکله ضبط‌کننده را پیدا کنید، در ایستگاه مخابراتی تا پایان ارسال زنده بمانید و در سد مسیر آخرین کشتی را باز کنید. نشان طلایی مقصد فعلی است. پس از انجام هدف، به چراغ خروج برسید. در هر ایست بازرسی جان، بسته‌های درمانی و خشاب‌ها دوباره پر می‌شوند.

بازی پیشرفت را هنگام رسیدن به ایست بازرسی و پایان هر مرحله در `%LOCALAPPDATA%\NightFrequency\field-record.txt` ذخیره می‌کند. گزینهٔ **Continue campaign** شما را به آخرین ایست بازرسی برمی‌گرداند. برای گرافیک مجتمع، در **Field settings** جزئیات را روی **Reduced** و اندازهٔ پنجره را روی **960 × 540** قرار دهید.

## Development

The simulation runs in Bevy App and ECS. Macroquad handles OpenGL rendering, input and audio. The standalone executable embeds the supplied Midnight model, signs and synthesized audio. Asset attribution ships in Notices.txt.

To rebuild the Windows GNU release, use stable Rust for x86_64-pc-windows-gnu with MinGW-w64 GCC and windres on PATH. Run `cargo +stable-gnu test --release --locked` and `cargo +stable-gnu build --release --locked`. Run `python tools/package_windows.py` with Python 3.11 or newer for the tested portable ZIP.

For the graphics check, pass `--render-check EXISTING_OUTPUT_DIRECTORY` to the executable. Add `--reduced` to check the smaller window and reduced scenery. The check captures the operator dossier, settings and all three mission sites, then writes frame-time percentiles and exits.

