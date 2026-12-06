<div dir="rtl" align="right">

# مرجع خط فرمان Forma (CLI)

Forma دو اجرای CLI با هسته مشترک دارد: باینری Native با نام `forma` و بسته WebAssembly مبتنی بر Node.js با نام `forma-3d`. نسخه مرجع این صفحه 0.4.5 است.

## فرمان‌های اصلی

| فرمان | کاربرد |
|---|---|
| `eval` | اجرای اسکریپت و در صورت درخواست، تولید فایل Mesh و تصویر |
| `lint` | بررسی قواعد کیفیت ساخت و تماس قطعات اسمبلی |
| `render` | تولید پیش‌نمایش PNG |
| `draw` | تولید نقشه ارتوگرافیک SVG |
| `spec` | نمایش نحو زبان، موضوعات تکمیلی یا GBNF |
| `mcp` | اجرای MCP Server؛ در Native باینری جداگانه است |
| `version` | نمایش نسخه |

## گزینه‌های مهم eval

| گزینه | پیش‌فرض | شرح |
|---|---|---|
| `--dialect` | `pipe` | انتخاب Forma-Pipe یا Forma-DSL |
| `--unit` | `m` | واحد اولیه مدل: m، cm، mm، um، in یا ft |
| `--strict` | فعال | الزام Watertight، صفر بودن Non-Manifold و حجم معتبر |
| `--no-strict` | غیرفعال | خاموش‌کردن رد خودکار بر اساس ناورداها؛ برای تحویل توصیه نمی‌شود |
| `--critique` | غیرفعال | افزودن گزارش Craftsmanship و تماس اسمبلی |
| `--json` | غیرفعال | چاپ Observation کامل به صورت JSON |
| `--scene` | غیرفعال | خروجی گرفتن از تمام قطعات نام‌گذاری‌شده |
| `--out` | ندارد | مسیر خروجی GLB، OBJ، STL، 3MF، STEP یا BLEND |
| `--render` | ندارد | مسیر PNG |
| `--view` | `quad` | زاویه دوربین: quad، front، back، right، left، top یا iso |
| `--size` | 512 | اندازه تصویر PNG بر حسب پیکسل |
| `--draw` | ندارد | مسیر خروجی نقشه SVG |

## نمونه‌های کاربردی

```bash
npx -y forma-3d eval --strict part.forma
npx -y forma-3d eval --strict --unit mm --out part.glb part.forma
npx -y forma-3d render --out preview.png part.forma
npx -y forma-3d draw --out blueprint.svg part.forma
npx -y forma-3d lint --json part.forma
npx -y forma-3d spec --topic curves
npx -y forma-3d spec --gbnf
```

برای اسمبلی چندقطعه‌ای از `--scene` استفاده کنید؛ در غیر این صورت ممکن است فقط آخرین قطعه تغییر یافته صادر شود.

## کدهای خروج

| کد | معنا |
|---|---|
| 0 | ارزیابی و خروجی‌های درخواستی موفق بوده‌اند |
| 1 | خطای نحو، ارزیابی، Export یا فایل |
| 2 | آرگومان نامعتبر یا فرمان ناشناخته |
| 3 | شکست کنترل سخت‌گیرانه هندسه مانند WT نامعتبر یا NM بزرگ‌تر از صفر |

## متغیرهای محیطی

- `BLENDER_BIN`: مسیر باینری Blender برای Export فایل BLEND.
- `FORMA_BIN`: مسیر باینری Forma برای Python Sandbox.

## تفاوت Native و WASM

هر دو نسخه نحو Forma-Pipe و Forma-DSL، واحدها و بیشتر قالب‌های خروجی مشترک را پشتیبانی می‌کنند. پل Blender برای خروجی BLEND به نصب محلی Blender نیاز دارد. در Native، MCP به صورت باینری جداگانه `forma-mcp` ساخته می‌شود؛ در بسته Node می‌توان از `forma-3d mcp` یا `forma-3d-mcp` استفاده کرد.

</div>
