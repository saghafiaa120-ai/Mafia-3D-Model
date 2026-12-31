<p align="center">
  <img src="assets/logo.png" width="116" alt="Night Frequency">
</p>

<h1 align="center">Night Frequency</h1>
<p align="center"><b>Offline FPS · Windows x64 · Rust + Bevy</b></p>
<p align="center"><a href="#build-and-verify">Build from source on Windows</a></p>

<div dir="rtl">

یک یدک‌کش بدون خدمه وارد بندر شده و رادیوی آن هنوز پیام می‌فرستد. در نقش **Midnight** ضبط‌صوت کشتی را پیدا کنید، منشأ پیام جعلی را تا ایستگاه مخابراتی تعقیب کنید و مسیر کشتی تخلیه را پیش از رسیدن به سد تغییر دهید.

## شروع بازی

این شاخه شامل کد منبع و دارایی‌های بازی است. برای ساخت بستهٔ ویندوز، دستورهای بخش [Build and verify](#build-and-verify) را اجرا کنید. فایل ZIP در پوشهٔ `dist` ساخته می‌شود.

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

هر پنج مأموریت از ابتدا قابل انتخاب‌اند و هر کدام ایست بازرسی جداگانه دارند. در صفحهٔ توجیهی با **R** می‌توانید مأموریت ذخیره‌شده را از اول شروع کنید. در ایست بازرسی، جان، خشاب‌ها، مواد منفجره و بسته‌های درمانی دوباره پر می‌شوند. برای بازگشت به ایست بازرسی، از **Continue campaign** وارد همان مأموریت شوید.

## گشت بی‌پایان (Free Roam)

حالت **Free roam — endless patrol** از منوی اصلی (یا کلید **F1**) مستقل از پنج مأموریت کمپین است و هیچ هدف، تایمر برد یا نقطهٔ خروجی ندارد. نقشه بی‌نهایت است و با حرکت شما بخش‌های تازه‌ای از محوطه همراه با سنگرها، دیوارهای کوتاه، سوله‌ها، کانتینرها، بشکه‌ها، تیرک‌های چراغ و آب‌نماها ساخته می‌شود. هرجا فضا کافی باشد، دو گروه سنگر و تا دو سکوی کوتاه دیگر در هر بخش ساخته می‌شود. دشمنان فقط در نیم‌دایرهٔ جلوی دید شما و تا حد امکان پشت پوشش ظاهر می‌شوند و هیچ‌گاه پشت سرتان تولید نمی‌شوند. در شروع فقط دو دشمن در صحنه هستند و بقیهٔ گشت با فاصلهٔ چند ثانیه یکی‌یکی و با فاصلهٔ کافی از هم وارد می‌شوند تا هیچ‌گاه جمعیتی ناگهانی ظاهر نشود. در این حالت هر دشمن ازپادرآمده یک بستهٔ درمانی، نیمی از خشاب را و مقداری از مواد منفجره را پر می‌کند (نارنجک با هر کشتن، کوکتل مولوتوف هر دو کشتن و آرپی‌جی هر سه کشتن). با **F2** یا در صفحهٔ توجیهی می‌توانید درجهٔ سختی را تغییر دهید: سقف دشمنان زنده در Recruit چهار، Operative پنج و Nightmare شش نفر است و تغییر درجه دشمنان تازه را هم به‌تدریج وارد می‌کند. رکورد و ایست‌های بازرسی کمپین در این حالت تغییر نمی‌کند.

## کنترل‌ها

| کلید | عملکرد |
|---|---|
| WASD و ماوس | حرکت و نگاه |
| G | فعال یا غیرفعال کردن پهپاد همراه در کمپین و مپ باز. پهپاد تا ۲۴ متر به نزدیک‌ترین دشمن در دید خود رگبار سه‌تایی می‌زند. هر تیر ۱۳ واحد آسیب می‌زند و بین رگبارها ۱٫۶۲ ثانیه مکث می‌کند. رد تیرهایش سبزآبی است. |
| Shift / Space | دویدن / پرش؛ برای بالا رفتن روی سنگر کوتاه، رو به آن حرکت کنید و Space را نگه دارید |
| C یا Ctrl | خم شدن؛ هنگام دویدن به جلو، سر خوردن |
| کلیک چپ / نگه‌داشتن کلیک راست | شلیک، ضربهٔ شمشیر، پرتاب نارنجک و مولوتوف یا شلیک آرپی‌جی / نشانه‌گیری (فقط تفنگ‌ها و شمشیر) |
| 3 سپس نگه‌داشتن کلیک راست | دوربین ۴ برابر اسنایپر، هر کلیک چپ یک شلیک، پنج گلوله در خشاب |
| 1 تا 8 یا چرخ ماوس | انتخاب سلاح: کاربین، کلت، اسنایپر Meridian SR، شمشیر، نارنجک ترکش، کوکتل مولوتوف، آرپی‌جی، شاتگان پمپی Tidebreaker 12 |
| 4 (شمشیر) | با کلیک چپ ضربه بزنید. با نگه داشتن آن، ضربه‌های مورب از دو جهت پشت سر هم اجرا می‌شوند. گوشه‌های تصویر هنگام ضربه لحظه‌ای قرمز می‌شوند و با برخورد تیغه، رنگ پررنگ‌تر می‌شود. |
| 5 (نارنجک) | هر کلیک یک نارنجک؛ پس از فیوز کوتاه منفجر می‌شود و به دشمنان پشت پوشش آسیب کمتری می‌زند |
| 6 (مولوتوف) | هر کلیک یک بطری آتش‌زا؛ با برخورد می‌شکند و محدوده‌ای شعله‌ور را برای چند ثانیه سوزان نگه می‌دارد |
| 7 (آرپی‌جی) | شلیک مستقیم به سمت نشانه، تخریب جعبه‌های نزدیک و ایجاد گودال قابل عبور روی زمین. ۱۰ گودال آخر در همان دور باقی می‌مانند. |
| 8 (شاتگان) | شاتگان پمپی Tidebreaker 12؛ هر کلیک یک فشنگ شش‌تیر خشاب را با ۸ ساچمهٔ پراکنده شلیک می‌کند، آسیب با فاصله کم می‌شود و پمپ بعد از هر شلیک کمی طول می‌کشد. با نگه‌داشتن کلیک راست نشانه‌گیری کنید. |
| R | تعویض خشاب |
| H | استفاده از بستهٔ درمانی هنگام آسیب‌دیدگی |
| M | نمایش نقشه تا وقتی کلید را نگه دارید |
| E | کنار هدف نگه دارید تا عملیات کامل شود |
| Esc / F2 | توقف و نمایش نمای روبه‌روی شخصیت، سلاح و پهپاد / تنظیمات حین مأموریت. در صفحهٔ توقف هم با نگه داشتن M نقشه را می‌بینید. |
| F1 (در منوی اصلی) | ورود به گشت بی‌پایان Free Roam |

## تنظیمات و پیشرفت

موسیقی هنگام درگیری تغییر می‌کند و پنج ثانیه بعد از آخرین صدای نبرد به حالت آرام برمی‌گردد. با **F2** و گزینهٔ صدا می‌توانید بلندی موسیقی و افکت‌ها را با هم تنظیم یا قطع کنید. همهٔ صداها داخل فایل اجرایی هستند.

- با **F2** در میانهٔ مأموریت، وضوح پنجره، جزئیات محیط، حساسیت ماوس، صدا و درجهٔ سختی را تنظیم کنید.
- حالت **Full** جزئیات محیط و نورپردازی بیشتری دارد. برای لپ‌تاپ‌های ضعیف، **Reduced** در اندازهٔ ۹۶۰×۵۴۰ سبک‌تر است. در هر دو حالت، بازی هنگام افت مداوم نرخ فریم وضوح صحنهٔ سه‌بعدی را کاهش می‌دهد و با بهتر شدن عملکرد آن را برمی‌گرداند. شمارندهٔ بالا سمت راست نرخ واقعی فریم را نشان می‌دهد.
- درجه‌های **Recruit**، **Operative** و **Nightmare** تعداد و قدرت دشمن‌ها را تغییر می‌دهند. مأموریت با دو یا سه نگهبان آغاز می‌شود. در درجهٔ معمولی تعداد کل گشت‌های اصلی پنج مأموریت به‌ترتیب ۵، ۵، ۶، ۶ و ۷ نفر است. بقیه با فاصلهٔ زمانی حداقل ۳ ثانیه و دست‌کم ۷ متر دور از یکدیگر وارد می‌شوند. سقف دشمنان زنده در سخت‌ترین درجه ۸ نفر است. تقویت‌های مأموریت دوم و ایست بازرسی نیز یکی‌یکی و با فاصله وارد می‌شوند تا هرگز چند دشمن هم‌زمان در یک نقطه ظاهر نشوند. در Free Roam سقف ۴، ۵ و ۶ نفر است و تغییر درجه همان‌جا جان دشمنان را به‌روز می‌کند و دشمنان تازه را به‌تدریج وارد می‌کند.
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

Add `--gear` to either command for a separate visual check of the eight grips, pause portraits, sword contact, the overhead chop, the per-weapon magazine seats, and the three explosions at fixed times. This mode skips timing reports.

## What this build adds

- **Weapon armory** (`customization.rs`): per-weapon finishes, procedural patterns (carbon weave, tiger stripe, hex grid, damascus, engraved scroll), accents, optics, muzzle devices, rail kits, magazines, sword blades/guards/grips, three saved loadout presets, a deterministic randomizer and an interactive 3D preview with orbit and zoom. Everything is cosmetic: ballistics, magazine size, reload timing and hit detection are untouched, and the loadout round-trips through the save record with factory fallback for old saves.
- **Credited CC0 assets baked in**: the Quaternius rapier and claymore blades (Poly Pizza) and the 4× scope replace procedural stand-ins, decoded lazily on first use so idle memory and startup stay flat (`tools/bake_arms.py` regenerates them from the source GLBs).
- **Weapon-specific reload animation**: the carbine rocks its curved magazine forward out of the well, the pistol strip falls straight from the grip, and the Meridian box magazine leaves to the left before reseating from above. Phase envelopes, staged cues, captions and dry-reload bolt racks keep their existing beats.
- **Sword combos**: two alternating diagonal sweeps then an overhead chop that lifts the blade high, lands low through the guard, staggers victims vertically and uses a softer camera kick. Reach and cadence are unchanged.
- **Ultra post pass**: faint edge chromatic fringing (two taps) and animated film grain; Low, Medium and High are untouched.
- **Quality presets and granular toggles**: Low/Medium/High/Ultra presets plus individual switches for shadows, textures, wet reflections, particles and environment effects, all persisted.

## Validation

`tools/package_windows.py` gates every change: `cargo fmt --check`, Clippy with warnings denied, and the release test suite (77 tests: combat, reload staging, save round-trips, geometry bounds, custom-loadout persistence). One final launch with `--render-check shots/full --gear` captured the screenshots and timing reports in `shots/full/` (1279×720 framebuffer, High detail, integrated-GPU laptop class). Measured results:

| Metric | Settled (200 frames, five sites) | Combat (900 frames, sprint/aim/fire) |
|---|---|---|
| Mean FPS | 52.4 | 63.9 |
| 1% low FPS | 10.1 | 13.0 |
| Median frame | 16.16 ms | 13.63 ms |
| p95 / p99 frame | 34.93 / 70.67 ms | 22.38 / 56.01 ms |
| Frames below 30 FPS | 13 | 16 |

Process counters sampled externally during the same 55-second run: average CPU 16.4% of all logical cores, peak working set 358 MB, mean GPU engine utilisation 16%. The per-process shared-usage counter sums engine instances on this driver and over-reports; per-process dedicated VRAM was not exposed, so VRAM figures are not claimed.

Two defects were found by this launch and fixed immediately after, verified by static analysis and the packaging gate only: the weapon shader failed its cross-stage precision link check on this driver (the game ran on its designed CPU-skinning fallback, so all captured visuals remain correct), and the new chromatic-aberration/grain uniforms were set as 64-bit floats and rejected. Because the rule for this pass was a single launch, the GPU skin path and the Ultra post effects were not re-verified at runtime — that is the one outstanding runtime check.

Remaining limitations: character animation stays procedural (blending, two-bone IK, state springs) rather than importing skeletal clip libraries such as ozz-animation or Mixamo, which would grow the binary and rework every actor; no skeletal-mesh streaming format was adopted (meshoptimizer/basis_universal) because the custom baked vertex/index bins already keep install size and load times low; the `--reduced` preset timings were not re-measured in this pass.

To regenerate the baked skies and pavement after a lighting or terrain change, run the rebuilt executable with `--bake-surfaces assets/sites`, then build the package again.

## Credits

The protagonist uses the supplied Midnight model. Guard heads and skin textures use MakeHuman community assets. Weapon finishes use [Metal 011](https://ambientcg.com/view?id=Metal011) and [Metal 028](https://ambientcg.com/view?id=Metal028) from ambientCG (CC0). The original grenade, launcher and bottle meshes use [Green Metal Rust](https://polyhaven.com/a/green_metal_rust) and [Hessian 230](https://polyhaven.com/a/hessian_230) from Poly Haven (CC0). Asset sources and license terms are in `assets/CREDITS.txt` and the portable package’s `Notices.txt`. [MakeHuman system assets](https://static.makehumancommunity.org/assets/assetpacks/makehuman_system_assets.html)
