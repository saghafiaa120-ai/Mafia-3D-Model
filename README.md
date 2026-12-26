# Night Frequency

بازی تیراندازی اول‌شخص آفلاین برای ویندوز ۶۴ بیتی. فایل فشرده را استخراج و **NightFrequency.exe** را اجرا کنید. در منوی اصلی **Open campaign** را انتخاب کنید تا تابلوی عملیات باز شود؛ یکی از پنج عملیات آزادشده را انتخاب کنید، سطح تهدید را تعیین کنید و سپس **Deploy Midnight** را بزنید. زبان داخل بازی انگلیسی است.

| کلید | عملکرد |
|---|---|
| WASD و ماوس | حرکت و نگاه |
| Shift / Space | دویدن / پرش |
| C یا Ctrl | خم شدن؛ هنگام دویدن به جلو، سر خوردن |
| کلیک چپ / نگه‌داشتن کلیک راست | شلیک یا ضربهٔ چاقو / نشانه‌گیری |
| 1 تا 4 یا چرخ ماوس | انتخاب سلاح: کاربین، کلت، تفنگ سنگین، چاقو |
| R | تعویض خشاب |
| H | استفاده از بستهٔ درمانی هنگام آسیب‌دیدگی |
| M | نمایش نقشه تا وقتی کلید را نگه دارید |
| E | کنار هدف نگه دارید تا عملیات کامل شود |
| Esc / F2 | توقف بازی / تنظیمات حین مأموریت |

## عملیات‌ها

پنج عملیات در دسترس است: **Dead Letter** (اسکلهٔ Sable Quay)، **Second Voice** (آرایهٔ Meridian)، **The Last Ferry** (سد Vey)، **Cold Store** (انبار انبارداری Blackfrost) و **Signal Hill** (تپهٔ مخابراتی Vesper). هر عملیات با عبور از عملیات قبلی باز می‌شود. نشان طلایی مقصد فعلی است؛ پس از انجام هدف به چراغ خروج برسید. در هر ایست بازرسی جان، بسته‌های درمانی و خشاب‌ها دوباره پر می‌شوند.

## سطح‌بندی و پیشرفت

- **سطح تهدید:** سه درجهٔ Recruit، Operative و Nightmare؛ درجه‌های بالاتر آسیب و جان دشمنان را بیشتر و گشت‌ها را تقویت می‌کنند، اما امتیاز بیشتری هم می‌دهند.
- **امتیاز و درجه:** در پایان هر عملیات بر اساس تعداد درگیری‌ها، زمان و دقت تیراندازی امتیاز و نشان (C تا S) محاسبه و بهترین رکورد ذخیره می‌شود.
- **سطح اپراتور:** مجموع بهترین امتیازها تجربه (XP) و سطح شما را می‌سازد؛ در کارت اپراتور منوی اصلی و تابلوی عملیات نمایش داده می‌شود.
- دشمنان کشته‌شده حدود سه ثانیه روی زمین می‌مانند و سپس در زمین فرو می‌روند و حذف می‌شوند.
- در حالت نشانه‌گیری و شلیک، هر سلاح پس‌زنی و پراکندگی مخصوص خود را دارد؛ چاقو در فاصلهٔ نزدیک ضربهٔ کشنده می‌زند.

بازی پیشرفت، درجهٔ تهدید و بهترین امتیازها را در `%LOCALAPPDATA%\NightFrequency\field-record.txt` ذخیره می‌کند. گزینهٔ **Continue campaign** شما را به تابلوی عملیات می‌برد. برای گرافیک مجتمع، در **Field settings** جزئیات را روی **Reduced** و اندازهٔ پنجره را روی **960 × 540** قرار دهید.

شمارندهٔ گوشهٔ بالا سمت راست نرخ واقعی نمایش فریم‌ها را نشان می‌دهد. در هر دو حالت Full و Reduced وضوح صحنه با زمان رندر تنظیم می‌شود و متن منو و HUD در وضوح پنجره باقی می‌ماند.

## Development

The simulation runs in Bevy App and ECS. Macroquad handles OpenGL rendering, input and audio. The standalone executable embeds the supplied Midnight model, signs and synthesized audio. Asset attribution ships in Notices.txt.

To rebuild the Windows GNU release, use stable Rust for x86_64-pc-windows-gnu with MinGW-w64 GCC and windres on PATH. Run `cargo +stable-gnu test --release --locked` and `cargo +stable-gnu build --release --locked`. Run `python tools/package_windows.py` with Python 3.11 or newer for the tested portable ZIP.

For the graphics check, pass `--render-check EXISTING_OUTPUT_DIRECTORY` to the executable. Add `--reduced` to check the smaller window and reduced scenery. The check captures the dossier, settings, all five mission sites and animation review frames (guard walk/aim/death, aim-down-sights, firing, knife, reload, healing and sprint), then records 200 settled frames in `frames.txt` and 900 frames of sprinting, aiming and firing in `combat.txt`.

The shipping game embeds the five baked sky and ground textures. After changing terrain or lighting, run the rebuilt executable with `--bake-surfaces assets/sites` from the repository root, then rebuild the package.
