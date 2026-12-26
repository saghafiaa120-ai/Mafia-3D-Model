<p align="center">
  <img src="assets/logo.png" width="116" alt="Night Frequency">
</p>

<h1 align="center">Night Frequency</h1>
<p align="center"><b>Offline FPS · Windows x64 · Rust + Bevy</b></p>
<p align="center"><a href="https://github.com/saghafiaa120-ai/Mafia-3D-Model/raw/refs/heads/codex/night-frequency/dist/NightFrequency-Windows-x64.zip"><b>دانلود نسخهٔ ویندوز</b></a></p>

<div dir="rtl">

یک یدک‌کش بدون خدمه وارد بندر شده و رادیوی آن هنوز پیام می‌فرستد. در نقش **Midnight** ضبط‌صوت کشتی را پیدا کنید، منشأ پیام جعلی را تا ایستگاه مخابراتی تعقیب کنید و مسیر کشتی تخلیه را پیش از رسیدن به سد تغییر دهید.

## شروع بازی

۱. بستهٔ ZIP را استخراج کنید و **NightFrequency.exe** را اجرا کنید. بازی آفلاین است و منوها به انگلیسی هستند.

۲. از **Open campaign** وارد تابلوی عملیات شوید. با ↑ و ↓ مرحله را انتخاب کنید، با ← و → درجهٔ سختی را تغییر دهید و Enter بزنید. در صفحهٔ توجیهی **Deploy Midnight** را انتخاب کنید.

۳. نشان طلایی را دنبال کنید و نزدیک هدف کلید **E** را نگه دارید. پس از دریافت پیام رادیویی به نقطهٔ خروج برگردید.

## مسیر عملیات

| مأموریت | محل | هدف |
|---|---|---|
| Dead Letter | اسکلهٔ Sable Quay | بازیابی ضبط‌صوت |
| Second Voice | آرایهٔ Meridian | راه‌اندازی ارتباط و دفاع از آن به مدت ۱۴ ثانیه |
| The Last Ferry | سد Vey | تغییر وضعیت دریچه در تاریکی شب |
| Cold Store | انبار Blackfrost | پیدا کردن دفتر پرداخت‌ها |
| Signal Hill | ارتفاعات Vesper | قطع فرستندهٔ جعلی |

هر پنج مأموریت از ابتدا قابل انتخاب‌اند و هر کدام ایست بازرسی جداگانه دارند. در صفحهٔ توجیهی با **R** می‌توانید مأموریت ذخیره‌شده را از اول شروع کنید. در ایست بازرسی، جان، خشاب‌ها و بسته‌های درمانی دوباره پر می‌شوند. برای بازگشت به ایست بازرسی، از **Continue campaign** وارد همان مأموریت شوید.

## کنترل‌ها

| کلید | عملکرد |
|---|---|
| WASD و ماوس | حرکت و نگاه |
| Shift / Space | دویدن / پرش |
| C یا Ctrl | خم شدن؛ هنگام دویدن به جلو، سر خوردن |
| کلیک چپ / نگه‌داشتن کلیک راست | شلیک یا ضربهٔ چاقو / نشانه‌گیری |
| 3 سپس نگه‌داشتن کلیک راست | دوربین ۴ برابر اسنایپر، هر کلیک چپ یک شلیک، پنج گلوله در خشاب |
| 1 تا 4 یا چرخ ماوس | انتخاب سلاح: کاربین، کلت، اسنایپر Meridian SR، چاقو |
| R | تعویض خشاب |
| H | استفاده از بستهٔ درمانی هنگام آسیب‌دیدگی |
| M | نمایش نقشه تا وقتی کلید را نگه دارید |
| E | کنار هدف نگه دارید تا عملیات کامل شود |
| Esc / F2 | توقف بازی / تنظیمات حین مأموریت |

## تنظیمات و پیشرفت

- با **F2** در میانهٔ مأموریت، وضوح پنجره، جزئیات محیط، حساسیت ماوس، صدا و درجهٔ سختی را تنظیم کنید.
- حالت **Full** جزئیات محیط و نورپردازی بیشتری دارد. برای لپ‌تاپ‌های ضعیف، **Reduced** در اندازهٔ ۹۶۰×۵۴۰ سبک‌تر است. در هر دو حالت، بازی هنگام افت مداوم نرخ فریم وضوح صحنهٔ سه‌بعدی را کاهش می‌دهد و با بهتر شدن عملکرد آن را برمی‌گرداند. شمارندهٔ بالا سمت راست نرخ واقعی فریم را نشان می‌دهد.
- درجه‌های **Recruit**، **Operative** و **Nightmare** تعداد و قدرت دشمن‌ها را تغییر می‌دهند. در درجهٔ معمولی، تعداد گشت‌های اولیه از ۶ تا ۹ نفر است. سقف دشمنان زنده در سخت‌ترین درجه ۱۰ نفر است.
- زمان، دقت و تعداد دشمنان ازپادرآمده روی امتیاز نهایی اثر دارند. بهترین امتیاز هر مأموریت در محاسبهٔ سطح شخصیت لحاظ می‌شود.

مسیر ذخیرهٔ خودکار بازی و تنظیمات در ویندوز

```text
%LOCALAPPDATA%\NightFrequency\field-record.txt
```

</div>

## Build and verify

Bevy App and ECS run the simulation. Macroquad handles OpenGL rendering, input and sound. The executable embeds the campaign assets. Use stable Rust for Windows GNU x64, MinGW-w64 GCC and windres on PATH, and Python 3.11 or newer.

```powershell
cargo +stable-gnu test --release --locked
python tools/package_windows.py
```

The packaging script checks formatting, runs Clippy with warnings denied, tests the release build and creates `dist/NightFrequency-Windows-x64.zip` with the executable, guide and notices.

To capture all five sites and measure frame times, run these commands from the repository root. Each output directory receives screenshots and timing reports for 200 settled frames and 900 frames of sprinting, aiming and firing.

```powershell
New-Item -ItemType Directory -Force shots/full, shots/reduced
./dist/NightFrequency/NightFrequency.exe --render-check shots/full
./dist/NightFrequency/NightFrequency.exe --render-check shots/reduced --reduced
```

To regenerate the baked skies and pavement after a lighting or terrain change, run the rebuilt executable with `--bake-surfaces assets/sites`, then build the package again.

## Credits

The protagonist uses the supplied Midnight model. Guard heads and skin textures use MakeHuman community assets. Weapon finishes use [Metal 011](https://ambientcg.com/view?id=Metal011) and [Metal 028](https://ambientcg.com/view?id=Metal028) from ambientCG (CC0). Asset sources and license terms are in `assets/CREDITS.txt` and the portable package’s `Notices.txt`. [MakeHuman system assets](https://static.makehumancommunity.org/assets/assetpacks/makehuman_system_assets.html)
