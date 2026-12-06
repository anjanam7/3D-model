<p align="center">
  <img src="Images/GitHub-Assets/MES-Divider.svg" width="100%" alt="MES Divider">
</p>

<div dir="rtl" align="right">

# MES-forma
### موتور سبک مدل‌سازی سه‌بعدی مبتنی بر Rust برای گردش‌کارهای هوش مصنوعی

**معمار الکترونیک صنعت | MEMAR ELECTRONIC SANAT (MES)**  
همراه شما در مسیر طراحی و ساخت مدارهای مطمئن

[مخزن MES-forma](https://github.com/MEMAR-ELECTRONIC-SANAT/MES-forma) · [پروژه اصلی Forma](https://github.com/wrong-nebula/forma) · [مستندات فنی](docs/README.md) · [مستندات فارسی](docs/fa/README.md)

**شاخه مستندشده:** `fix/audit-hardening`

</div>

<p align="center">
  <img src="assets/readme_hero.png" width="100%" alt="Forma 3D modeling engine">
</p>

<div dir="rtl" align="right">

## ۱. معرفی پروژه

**Forma** یک موتور مدل‌سازی هندسی سه‌بعدی است که با زبان **Rust** توسعه یافته و برای عامل‌های هوش مصنوعی (AI Agents)، اتوماسیون، محیط‌های ابری، CI و ابزارهای توسعه طراحی شده است. این موتور بدون نیاز به رابط گرافیکی دسکتاپ یا GPU می‌تواند مدل‌های مش چندوجهی (Polygon Mesh) را ایجاد، ویرایش، تحلیل و صادر کند.

هسته پروژه از طریق زبان توصیفی **Forma-Pipe** کنترل می‌شود. در این زبان، مدل با دستورهای قابل خواندن و زنجیره‌ای ساخته می‌شود؛ برای مثال:

```forma
units("mm")
plate = box(40, 25, 4)
  | bevel(vertical, 1.0, segs=3)
  | cut(cyl(3, 8), at=[(-12, 0, 0), (12, 0, 0)])
```

این نمونه یک صفحه ۴۰×۲۵ میلی‌متری با ضخامت ۴ میلی‌متر، لبه‌های پخ‌خورده و دو سوراخ ایجاد می‌کند. برای اطمینان از صحت نحو و محدودیت هر عملگر، مرجع نسخه نصب‌شده را با `forma spec` دریافت کنید.

> این مخزن Fork پروژه اصلی [wrong-nebula/forma](https://github.com/wrong-nebula/forma) است. قابلیت‌های بالادستی باید از توسعه‌ها و تغییرات اختصاصی MES تفکیک شوند. حفظ مجوز، اعلان‌های حقوقی و انتساب پروژه اصلی ضروری است.

## ۲. قابلیت‌ها

- **Forma-Pipe:** زبان توصیفی برای تعریف قطعات و زنجیره عملیات هندسی.
- **هسته Rust:** محاسبات هندسی و پردازش مش با کنترل ناوردایی‌های توپولوژیک.
- **عملیات مدل‌سازی:** Primitiveها، Boolean، Bevel، Shell، Subdivision، Loft، Sweep، Thread و Pattern.
- **اعتبارسنجی:** کنترل Watertightness، لبه‌های Non-Manifold، حجم، ابعاد، مقاطع و فاصله قطعات.
- **پیش‌نمایش بدون GPU:** تولید PNG چندنما و نقشه SVG.
- **قالب‌های تبادل:** GLB، OBJ، STL، 3MF، STEP، SVG و PNG؛ خروجی BLEND از طریق پل Blender محلی.
- **روش‌های اجرا:** Native CLI، بسته npm مبتنی بر WASM، API جاوااسکریپت و سرور MCP.
- **اتوماسیون:** قابلیت استفاده در Agentها، اسکریپت‌ها، CI و محیط‌های فاقد رابط گرافیکی.

### محدودیت مهم خروجی CAD

Forma یک موتور هندسی مش‌محور است و جایگزین کامل یک سامانه CAD پارامتریک مبتنی بر سطوح تحلیلی یا NURBS نیست. خروجی STEP این پروژه را نباید بدون بررسی، معادل مدل STEP دارای سطوح دقیق تحلیلی دانست. برای قطعاتی که تلرانس، رزوه استاندارد، سطوح آب‌بندی یا انطباق مکانیکی دقیق دارند، خروجی باید در نرم‌افزار CAD مقصد بررسی شود.

## ۳. روش‌های مختلف استفاده

### روش A — اجرای سریع با npm و WebAssembly

این روش برای شروع سریع و سیستم‌هایی که نمی‌خواهند Rust را نصب کنند مناسب است.

**پیش‌نیاز:** Node.js نسخه ۱۸ یا جدیدتر و npm/npx.

بررسی نسخه:

```bash
node --version
npm --version
```

اجرای مستقیم CLI بدون نصب سراسری:

```bash
npx -y forma-3d --version
npx -y forma-3d spec
```

ساخت یک قطعه و تولید خروجی:

```bash
npx -y forma-3d eval --strict --unit mm \
  --out bracket.glb \
  --render bracket.png \
  --draw bracket.svg <<'EOF'
units("mm")
bracket = box(40, 25, 4)
  | bevel(vertical, 1, segs=3)
  | cut(cyl(3, 8), at=[(-12, 0, 0), (12, 0, 0)])
EOF
```

فایل‌های خروجی:
- `bracket.glb`: مدل سه‌بعدی
- `bracket.png`: پیش‌نمایش چهارنما
- `bracket.svg`: نقشه فنی سه‌نمای ارتوگرافیک

برای نصب دائمی CLI (اختیاری):

```bash
npm install -g forma-3d
forma --version
```

### روش B — ساخت نسخه Native با Rust

این روش برای توسعه، اجرای مکرر، دسترسی مستقیم به فایل‌های محلی و استفاده از باینری Native مناسب است.

**پیش‌نیازها:** Git، Rust و Cargo.

```bash
git clone https://github.com/MEMAR-ELECTRONIC-SANAT/MES-forma.git
cd MES-forma
cargo build --release
```

پس از ساخت، باینری‌ها در مسیر `target/release/` قرار می‌گیرند. برای اجرای نسخه اصلی CLI:

```bash
./target/release/forma --version
./target/release/forma spec
```

در Windows نام فایل اجرایی معمولاً پسوند `.exe` دارد.

### روش C — استفاده از CLI برای فایل‌های پروژه

یک فایل متنی با پسوند `.forma` بسازید؛ برای مثال `enclosure.forma`:

```forma
units("mm")

body = box(60, 40, 20, z0=0)
  | bevel(vertical, 2, segs=3)
  | shell(2, open_top=true)

hole_tool = cyl(2.5, 30)
body = body
  | cut(hole_tool, at=[(-20, 0, 10), (20, 0, 10)])
```

فرمان‌های متداول:

```bash
forma eval --strict enclosure.forma
forma eval --strict --out enclosure.glb enclosure.forma
forma render --out preview.png enclosure.forma
forma draw --out blueprint.svg enclosure.forma
forma lint --json enclosure.forma
forma spec --topic curves
forma spec --gbnf
forma inspect enclosure.glb
```

**نکته اسمبلی چندقطعه‌ای:** اگر اسکریپت چند قطعه نام‌گذاری‌شده تولید می‌کند، برای خروجی گرفتن از تمام قطعات از `--scene` استفاده کنید. در حالت پیش‌فرض ممکن است فقط آخرین قطعه تغییر‌یافته صادر شود.

```bash
forma eval --strict --scene \
  --out assembly.glb --render assembly.png \
  --draw assembly.svg assembly.forma
```

### روش D — استفاده در JavaScript و TypeScript

بسته `forma-3d` رابط‌های برنامه‌نویسی برای بارگذاری موتور WASM، ارزیابی کد و تولید خروجی فراهم می‌کند.

نصب در پروژه:

```bash
npm install forma-3d
```

نمونه حداقلی Node.js:

```javascript
import { evalPipe, exportMesh, renderPng } from "forma-3d";
import { writeFile } from "node:fs/promises";

const code = `
  units("mm")
  part = box(30, 20, 4) | cut(cyl(3, 8))
`;

const observation = await evalPipe(code, { strict: true });
console.log(observation.text);

const glb = await exportMesh(code, "glb");
await writeFile("part.glb", glb);

const png = await renderPng(code, 512);
await writeFile("part.png", png);
```

برای امضای دقیق توابع و گزینه‌ها، به [مرجع API](docs/reference/apis.md) مراجعه کنید. در مرورگر و Edge باید از entry point سازگار با محیط Web استفاده شود؛ APIهای فایل محلی Node.js را نباید در مرورگر فرض کرد.

### روش E — استفاده از Docker و سرویس HTTP

مخزن دارای مسیر ساخت سرویس HTTP اختیاری و Dockerfile است. این روش برای ارائه پردازش مدل به چند کلاینت یا اتصال به سامانه‌های دیگر مناسب است؛ اما با MCP یکسان نیست.

ابتدا Dockerfile و راهنمای استقرار را بررسی کنید:

```bash
docker build -t mes-forma .
docker run --rm -p 8080:8080 mes-forma
```

در صورت فعال بودن سرویس، سلامت آن را بررسی کنید:

```bash
curl http://127.0.0.1:8080/health
```

مسیرهای HTTP و پارامترهای دقیق را از [راهنمای استقرار](docs/how-to/deploy-http-server.md) و [مرجع API](docs/reference/apis.md) بررسی کنید. اگر image پیش‌فرض یا Dockerfile شاخه انتخابی شما متفاوت است، دستورهای بالا را بدون بررسی تنظیمات آن شاخه اجرا نکنید.

## ۴. آموزش اتصال به ابزارهای هوش مصنوعی از طریق MCP

### MCP چیست؟

**Model Context Protocol (MCP)** یک پروتکل استاندارد برای در اختیار قرار دادن ابزارها و منابع نرم‌افزاری به مدل‌های هوش مصنوعی است. در این معماری، کلاینت هوش مصنوعی به یک MCP Server متصل می‌شود و ابزارهای تعریف‌شده در سرور را فراخوانی می‌کند.

Forma یک MCP Server با انتقال **STDIO** و پیام‌های **JSON-RPC 2.0** ارائه می‌کند. این پیاده‌سازی یک MCP Server محلی است؛ بنابراین نباید آن را به‌عنوان MCP مبتنی بر HTTP یا سرویس عمومی اینترنتی معرفی کرد.

### معماری اتصال

```text
AI Client / Agent
       |
       | MCP over STDIO
       | JSON-RPC 2.0
       v
Forma MCP Server
(forma-3d-mcp / forma-mcp)
       |
       v
Forma Engine (Rust / WASM)
       |
       +---- Forma-Pipe evaluation
       +---- Geometry inspection
       +---- Transaction control
       +---- Export / Preview
```

### چهار ابزار اصلی MCP

| نام ابزار | کاربرد | ورودی‌های مهم |
|---|---|---|
| `eval` | اجرای اسکریپت Forma-Pipe و ساخت یا ویرایش مدل | `code`، `strict`، `out`، `scene` |
| `inspect` | مشاهده وضعیت هندسه، بررسی قطعه یا lint | `part`، `lint`، `topic` |
| `tx` | مدیریت checkpoint، بازگشت و undo | `action`، `tag` |
| `export` | صدور فایل و تصویر از مدل موجود در Session | `path` یا `paths`، `scene`، `view` |

- `eval` به‌صورت پیش‌فرض `strict=true` دارد و در صورت شکست بررسی‌های سخت‌گیرانه، تغییر نامعتبر را بازگردانی می‌کند.
- `inspect` بدون پارامتر، وضعیت صحنه را می‌خواند؛ با `part` یک قطعه مشخص و با `lint=true` گزارش کنترل کیفیت را ارائه می‌کند.
- `tx` از `checkpoint`، `rollback`، `undo` و `reset` پشتیبانی می‌کند.
- `export` می‌تواند فایل‌هایی مانند GLB، STEP، 3MF، STL، OBJ، SVG، PNG و BLEND (با وجود Blender محلی) تولید کند.
- برای اسمبلی چندقطعه‌ای، `scene=true` را فعال کنید.

### روش ۱: اتصال با npx (بدون کامپایل Rust)

در این روش Node.js و دسترسی به npm برای دریافت بسته لازم است. نیازی به نصب سراسری Forma نیست.

پیکربندی عمومی MCP:

```json
{
  "mcpServers": {
    "forma": {
      "command": "npx",
      "args": ["-y", "-p", "forma-3d", "forma-3d-mcp"]
    }
  }
}
```

این پیکربندی را در فایل تنظیمات MCP کلاینت سازگار قرار دهید. مسیر فایل تنظیمات به برنامه و سیستم‌عامل بستگی دارد.

### روش ۲: اتصال به باینری Native

ابتدا پروژه را بسازید:

```bash
cargo build --release
```

سپس مسیر مطلق باینری `forma-mcp` را در تنظیمات کلاینت وارد کنید:

```json
{
  "mcpServers": {
    "forma": {
      "command": "/absolute/path/to/MES-forma/target/release/forma-mcp",
      "args": []
    }
  }
}
```

در Windows مسیر باینری را با مسیر واقعی `forma-mcp.exe` جایگزین کنید. استفاده از مسیر مطلق، خطاهای ناشی از Working Directory را کاهش می‌دهد.

### نمونه پیکربندی برای Codex

در فایل پیکربندی TOML کلاینت Codex:

```toml
[mcp_servers.forma]
command = "npx"
args = ["-y", "-p", "forma-3d", "forma-3d-mcp"]
```

برای نسخه Native:

```toml
[mcp_servers.forma]
command = "/absolute/path/to/target/release/forma-mcp"
args = []
```

### نمونه پیکربندی برای Claude Code

با CLI:

```bash
claude mcp add forma -- npx -y -p forma-3d forma-3d-mcp
claude mcp list
```

برای حذف اتصال:

```bash
claude mcp remove forma
```

### نمونه پیکربندی برای Cursor

در فایل MCP پروژه یا تنظیمات کاربر، ورودی JSON عمومی بالا را در بخش `mcpServers` قرار دهید. سپس MCP را از پنل ابزارها بررسی و در صورت نیاز Cursor را Reload کنید.

### آزمون مستقیم MCP

برای بررسی اینکه سرور به‌درستی اجرا می‌شود و ابزارها را معرفی می‌کند:

```bash
printf '%s\\n%s\\n' \\
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \\
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \\
  | npx -y -p forma-3d forma-3d-mcp
```

پاسخ باید شامل اطلاعات سرور و فهرست چهار ابزار `eval`، `inspect`، `tx` و `export` باشد. پس از تغییر تنظیمات، ممکن است لازم باشد کلاینت MCP را Restart یا Reload کنید.

### مثال عملی ۱ — ساخت محفظه الکترونیکی

درخواست پیشنهادی به Agent:

```text
Create a small electronic enclosure in Forma.

Requirements:
- Dimensions: 80 x 50 x 25 mm
- Wall thickness: 2 mm
- Open top
- Four mounting holes
- Rounded vertical corners
- Export the complete model as GLB
- Generate a four-view PNG preview
- Keep strict geometry validation enabled
```

Agent می‌تواند با ابزار `eval` کد مناسب را اجرا کند:

```json
{
  "code": "units(\"mm\")\ncase = box(80, 50, 25, z0=0) | bevel(vertical, 2, segs=3) | shell(2, open_top=true)\ncase = case | cut(cyl(2, 35), at=[(-34,-19,12), (34,-19,12), (-34,19,12), (34,19,12)])",
  "strict": true,
  "out": ["enclosure.glb", "enclosure.png"],
  "scene": true,
  "size": 512,
  "view": "quad"
}
```

این نمونه الگوی فراخوانی ابزار است؛ هندسه نهایی، جهت سوراخ‌ها، ضخامت موضعی و فاصله از دیواره باید با خروجی واقعی بررسی شود.

### مثال عملی ۲ — بررسی مدل و یافتن ایرادها

فراخوانی ابزار `inspect`:

```json
{
  "lint": true
}
```

برای بررسی یک قطعه مشخص:

```json
{
  "part": "case"
}
```

Agent باید نتیجه را تفسیر کند و مواردی مانند `WT`، `NM`، حجم، ابعاد و هشدارهای هندسی را گزارش دهد. خروجی موفق یک مرحله به‌تنهایی تضمین‌کننده مناسب بودن قطعه برای ساخت واقعی نیست.

### مثال عملی ۳ — checkpoint و بازگشت

قبل از یک تغییر آزمایشی:

```json
{
  "action": "checkpoint",
  "tag": "before-mounting-changes"
}
```

اگر نتیجه مطلوب نبود:

```json
{
  "action": "rollback",
  "tag": "before-mounting-changes"
}
```

برای بازگرداندن آخرین ارزیابی:

```json
{
  "action": "undo"
}
```

### مثال عملی ۴ — خروجی گرفتن از اسمبلی

پس از ساخت چند قطعه نام‌گذاری‌شده:

```json
{
  "paths": ["assembly.glb", "assembly.png", "assembly.svg"],
  "scene": true,
  "size": 768,
  "view": "quad"
}
```

توجه: ابزار `export` از Session فعلی خروجی می‌گیرد؛ ابتدا باید مدل در همان نشست با `eval` ساخته شده باشد.

### نکات امنیتی و عیب‌یابی MCP

1. **STDIO یک اتصال محلی است:** برنامه MCP به‌عنوان یک Process فرزند کلاینت اجرا می‌شود. این تنظیم به‌خودی‌خود یک سرور شبکه‌ای ایجاد نمی‌کند.
2. **مسیر اجرایی:** اگر سرور پیدا نشد، مسیر `npx` یا مسیر مطلق باینری Native را بررسی کنید.
3. **نسخه Node.js:** برای روش npm، Node.js نسخه ۱۸ یا بالاتر لازم است.
4. **Restart کلاینت:** پس از تغییر تنظیمات، کلاینت را Reload یا Restart کنید.
5. **خروجی استاندارد:** در پیاده‌سازی STDIO، خروجی پروتکل روی stdout است؛ پیام‌های تشخیصی نباید جریان JSON-RPC را مخدوش کنند.
6. **ثبت گزارش:** گزینه `--log` یا متغیر `FORMA_MCP_LOG` برای ثبت Journal نشست وجود دارد. فایل گزارش ممکن است کدها و آرگومان‌های ارسالی را در بر بگیرد؛ آن را در مخزن عمومی منتشر نکنید.
7. **مجوز فایل‌ها:** مسیر ذخیره خروجی باید برای Process سرور قابل نوشتن باشد. از مسیرهای مطلق و پوشه‌ای که دسترسی آن را کنترل می‌کنید استفاده کنید.
8. **ایمنی طراحی:** `strict=true` کنترل توپولوژی را انجام می‌دهد، نه تأییدیه مهندسی، تحلیل تنش، حرارت، EMC یا انطباق استاندارد.

## ۵. نمونه‌های بیشتر Forma-Pipe

### صفحه سوراخ‌دار

```forma
units("mm")
plate = box(100, 60, 5)
  | cut(cyl(4, 10), at=[(-35,-20,0), (35,-20,0), (-35,20,0), (35,20,0)])
```

### چرخ‌دنده ساده

```forma
units("mm")
gear_a = gear(12, module=2, h=8, bore=3)
gear_b = gear(24, module=2, h=8, bore=4)
  | move(36, 0, 0)
```

فاصله مرکز دو چرخ‌دنده در این مثال ۳۶ میلی‌متر است. در طراحی نهایی باید لقی، پروفیل دندانه، جهت دوران و شرایط درگیری کنترل شوند.

### پیچ رزوه‌دار

```forma
units("mm")
shaft = thread(3.2, 4, 1.0, 8)
```

این مثال یک هندسه رزوه‌ای ایجاد می‌کند؛ برای ادعای انطباق با استاندارد رزوه، ابعاد و پروفیل باید جداگانه اندازه‌گیری و بررسی شوند.

## ۶. واحدها و مدیریت اسمبلی

واحد پیش‌فرض موتور متر است. برای قطعات مکانیکی و چاپ سه‌بعدی بهتر است واحد را در ابتدای اسکریپت مشخص کنید:

```forma
units("mm")
```

واحدهای قابل استفاده در CLI/API طبق مرجع پروژه شامل `m`، `cm`، `mm`، `um`، `in` و `ft` هستند.

برای اسمبلی:
- به هر قطعه نام مشخص اختصاص دهید.
- قطعات موقت را با پیشوند `_` تعریف کنید تا وارد فهرست قطعات نهایی نشوند.
- برای خروجی کامل از `scene=true` یا `--scene` استفاده کنید.
- پیش از تحویل، مدل را با `strict` و ابزار `inspect` بررسی کنید.

## ۷. ساختار مهم مخزن

| مسیر | توضیح |
|---|---|
| `crates/` | Crateهای Rust و هسته هندسی |
| `bin/` | CLI و MCP Server مبتنی بر Node/WASM |
| `lib/` | رابط‌های WASM و JavaScript |
| `docs/` | آموزش‌ها، مرجع API و مستندات معماری |
| `assets/` | تصاویر و مدل‌های نمونه |
| `bench/` | آزمون‌ها، Benchmark و ابزارهای ارزیابی |
| `contribute/` | طرح‌ها و یادداشت‌های توسعه |
| `Images/` | دارایی‌های گرافیکی هویت بصری MES |
| `SKILL.md` | راهنمای Agent برای کار با Forma |
| `AGENTS.md` | دستورالعمل‌های عامل‌های کدنویس |
| `ROADMAP.md` | نقشه راه توسعه |

## ۸. آزمون و کنترل کیفیت

برای اجرای آزمون‌های بسته npm:

```bash
npm test
```

برای ساخت و بررسی نسخه Native:

```bash
cargo build --release
cargo test --workspace
```

برای بررسی Benchmarkها، وابستگی‌های Python و روش اجرای هر اسکریپت را در [bench/README.md](bench/README.md) مطالعه کنید. اجرای کامل Benchmark ممکن است به Blender، بسته‌های Python یا کلید API سرویس‌های مدل زبانی نیاز داشته باشد.

## ۹. مستندات تکمیلی

| موضوع | راهنما |
|---|---|
| فهرست مستندات | [docs/README.md](docs/README.md) |
| راه‌اندازی توسط Agent | [docs/agent-setup.md](docs/agent-setup.md) |
| اتصال AI Agent و MCP | [connect-ai-agents.md](docs/how-to/connect-ai-agents.md) |
| مرجع MCP و API | [apis.md](docs/reference/apis.md) |
| مرجع CLI | [cli.md](docs/reference/cli.md) |
| آموزش ساخت قطعه | [first-part.md](docs/tutorials/first-part.md) |
| واحدها و قالب‌ها | [language-and-formats.md](docs/reference/language-and-formats.md) |
| استقرار HTTP و Docker | [deploy-http-server.md](docs/how-to/deploy-http-server.md) |
| مشارکت در توسعه | [CONTRIBUTING.md](CONTRIBUTING.md) |
| نقشه راه | [ROADMAP.md](ROADMAP.md) |

## ۱۰. شاخه‌های مخزن

- `main`: شاخه اصلی و مبنای مستندات عمومی.
- `chore/w4-gemini4-defaults`: شاخه تغییرات مرتبط با تنظیمات پیش‌فرض W4/Gemini 4؛ وضعیت دقیق تغییرات را از تاریخچه Commit همان شاخه دنبال کنید.
- `fix/audit-hardening`: شاخه اصلاحات و سخت‌سازی مرتبط با Audit؛ وضعیت دقیق تغییرات را از تاریخچه Commit همان شاخه دنبال کنید.

README هر شاخه باید همراه همان شاخه به‌روزرسانی شود؛ قابلیت‌هایی که فقط در یک شاخه وجود دارند نباید به‌عنوان قابلیت قطعی شاخه دیگر معرفی شوند.

## ۱۱. پروژه اصلی، انتساب و مجوز

این مخزن از پروژه متن‌باز [Forma](https://github.com/wrong-nebula/forma) منشعب شده است.

- توسعه‌دهنده پروژه بالادستی: [Nebula / wrong-nebula](https://github.com/wrong-nebula)
- بسته: `forma-3d`
- نسخه بررسی‌شده در مستندات بالادستی: `0.4.5`
- مجوز: **GNU GPL v3.0 or later**
- فایل مجوز: [LICENSE](LICENSE)

در بازنشر یا توزیع نسخه تغییر‌یافته، الزامات GPL، اعلان‌های حقوقی و کد منبع متناظر را رعایت کنید. تغییرات MES باید با شرح روشن، تاریخ و Commit مشخص شوند.

## نمونه پروژه‌های MES

دو مدل آغازین قابل ویرایش در پوشه `examples/` قرار گرفته‌اند:

- [محفظه الکترونیکی](examples/mes-electronics-enclosure/README.md): پوسته اولیه ۸۰×۵۰×۲۵ میلی‌متر با محل‌های نصب نمونه.
- [صفحه نصب](examples/mes-mounting-plate/README.md): صفحه سوراخ‌دار با واحد میلی‌متر.

برای تولید فایل‌های GLB، PNG و SVG، دستورهای README هر مثال را اجرا کنید. فایل‌های تصویری واقعی حاصل از اجرای موتور در این Commit قرار نگرفته‌اند؛ تا پیش از اجرای محلی و بازبینی خروجی، نباید تصویر مفهومی را به‌عنوان Render واقعی Forma معرفی کرد.

## ۱۲. تهیه و تدوین

**معمار الکترونیک صنعت | MEMAR ELECTRONIC SANAT (MES)**  
همراه شما در مسیر طراحی و ساخت مدارهای مطمئن

- GitHub: [MEMAR-ELECTRONIC-SANAT](https://github.com/MEMAR-ELECTRONIC-SANAT)
- Telegram: [@Memar_Electronic](https://t.me/Memar_Electronic)
- Instagram: [Memar.Electronic](https://www.instagram.com/Memar.Electronic)
- Email: [Memari.h@gmail.com](mailto:Memari.h@gmail.com)

</div>

<p align="center">
  <img src="Images/GitHub-Assets/MES_Animated_Logo_640x480.svg" width="150" alt="MES Animated Logo">
</p>

---

<p align="center">
  <img src="Images/GitHub-Assets/MES-Divider.svg" width="100%" alt="MES Divider">
</p>

# MES-forma
### A Lightweight Rust-Based 3D Modeling Engine for AI Workflows

**MEMAR ELECTRONIC SANAT (MES)**  
*Your partner on the path to designing and building reliable circuits.*

[ MES-forma repository](https://github.com/MEMAR-ELECTRONIC-SANAT/MES-forma) · [Upstream Forma](https://github.com/wrong-nebula/forma) · [Technical documentation](docs/README.md) · [Persian documentation](docs/fa/README.md)

**Documented branch:** `fix/audit-hardening`

<p align="center">
  <img src="assets/readme_hero.png" width="100%" alt="Forma 3D modeling engine">
</p>

## 1. Project Overview

**Forma** is a pure-Rust 3D geometry and polyhedral mesh modeling engine designed for AI agents, automation, CI pipelines, cloud environments, and developer tooling. It creates, edits, inspects, validates, previews, and exports 3D models without requiring a desktop GUI or GPU.

Models are described using **Forma-Pipe**, a compact declarative language:

```forma
units("mm")
plate = box(40, 25, 4)
  | bevel(vertical, 1.0, segs=3)
  | cut(cyl(3, 8), at=[(-12, 0, 0), (12, 0, 0)])
```

This example creates a 40 × 25 × 4 mm plate with beveled vertical edges and two cylindrical cuts. Use `forma spec` to retrieve the language reference shipped with the installed version.

> This repository is a fork of [wrong-nebula/forma](https://github.com/wrong-nebula/forma). Upstream attribution, license notices, and source references must be retained. MES-specific changes should be clearly separated and documented.

## 2. Features

- Declarative Forma-Pipe modeling language.
- Pure-Rust geometry and polygon mesh processing.
- Boolean operations, bevel, shell, subdivision, loft, sweep, threads, and patterns.
- Topology and geometry checks, including watertightness and non-manifold edges.
- Zero-GPU PNG previews and SVG engineering drawings.
- GLB, OBJ, STL, 3MF, STEP, SVG, and PNG export; BLEND through a local Blender bridge.
- Native CLI, npm/WebAssembly, JavaScript APIs, and an MCP server.
- Suitable for automation, agents, CI, edge, and selected offline workflows.

### CAD scope and limitations

Forma is a mesh-oriented geometry engine, not a complete parametric CAD system based on analytic surfaces or NURBS. Its faceted STEP output must not be assumed to contain exact analytic cylinders or NURBS surfaces. Validate tolerances, threads, mating faces, sealing surfaces, and manufacturing requirements in the target CAD system.

## 3. Ways to Use Forma

### A. npm and WebAssembly (quick start)

Requires Node.js 18 or later.

```bash
node --version
npm --version
npx -y forma-3d --version
npx -y forma-3d spec
```

Generate a model and preview:

```bash
npx -y forma-3d eval --strict --unit mm \
  --out bracket.glb --render bracket.png --draw bracket.svg <<'EOF'
units("mm")
bracket = box(40, 25, 4)
  | bevel(vertical, 1, segs=3)
  | cut(cyl(3, 8), at=[(-12, 0, 0), (12, 0, 0)])
EOF
```

Optional global installation:

```bash
npm install -g forma-3d
forma --version
```

### B. Native Rust build

Requires Git, Rust, and Cargo.

```bash
git clone https://github.com/MEMAR-ELECTRONIC-SANAT/MES-forma.git
cd MES-forma
cargo build --release
./target/release/forma --version
./target/release/forma spec
```

On Windows, the executable normally has an `.exe` suffix.

### C. CLI and script files

Save a model in `enclosure.forma`:

```forma
units("mm")
body = box(60, 40, 20, z0=0)
  | bevel(vertical, 2, segs=3)
  | shell(2, open_top=true)
```

Common commands:

```bash
forma eval --strict enclosure.forma
forma eval --strict --out enclosure.glb enclosure.forma
forma render --out preview.png enclosure.forma
forma draw --out blueprint.svg enclosure.forma
forma lint --json enclosure.forma
forma spec --topic curves
forma spec --gbnf
forma inspect enclosure.glb
```

For assemblies with multiple named parts, use `--scene` to export or render all parts. Without it, the default may export only the last-modified part.

```bash
forma eval --strict --scene --out assembly.glb \
  --render assembly.png --draw assembly.svg assembly.forma
```

### D. JavaScript and TypeScript

Install the package:

```bash
npm install forma-3d
```

Minimal Node.js example:

```javascript
import { evalPipe, exportMesh, renderPng } from "forma-3d";
import { writeFile } from "node:fs/promises";

const code = `
  units("mm")
  part = box(30, 20, 4) | cut(cyl(3, 8))
`;

const observation = await evalPipe(code, { strict: true });
console.log(observation.text);

const glb = await exportMesh(code, "glb");
await writeFile("part.glb", glb);

const png = await renderPng(code, 512);
await writeFile("part.png", png);
```

See the [API reference](docs/reference/apis.md) for exact signatures and options. Browser and Edge applications should use the compatible Web entry point rather than assuming Node.js filesystem APIs are available.

### E. Docker and HTTP service

The repository includes an optional HTTP server build path and a Dockerfile. This deployment mode is distinct from MCP.

```bash
docker build -t mes-forma .
docker run --rm -p 8080:8080 mes-forma
curl http://127.0.0.1:8080/health
```

Consult [deployment documentation](docs/how-to/deploy-http-server.md) and the [API reference](docs/reference/apis.md) for the actual routes and configuration. Verify the selected branch's Dockerfile before relying on these commands.

## 4. Connecting AI Tools Through MCP

### What is MCP?

The **Model Context Protocol (MCP)** is a standard way for AI applications to discover and invoke external tools. An MCP client connects to an MCP server, discovers its available tools, and calls them with structured arguments.

Forma provides a local MCP server using **STDIO** transport and **JSON-RPC 2.0**. This implementation should not be described as a remote HTTP MCP endpoint.

### Architecture

```text
AI Client / Agent
       |
       | MCP over STDIO
       | JSON-RPC 2.0
       v
Forma MCP Server
(forma-3d-mcp / forma-mcp)
       |
       v
Forma Engine (Rust / WASM)
       |
       +---- Forma-Pipe evaluation
       +---- Geometry inspection
       +---- Transaction control
       +---- Export / Preview
```

### The four MCP tools

| Tool | Purpose | Important arguments |
|---|---|---|
| `eval` | Run Forma-Pipe and create or modify models | `code`, `strict`, `out`, `scene` |
| `inspect` | Inspect scene, a part, or lint results | `part`, `lint`, `topic` |
| `tx` | Checkpoint, rollback, undo, or reset | `action`, `tag` |
| `export` | Export files and previews from the current session | `path` or `paths`, `scene`, `view` |

- `eval` defaults to `strict=true` and rolls back invalid strict evaluations.
- `inspect` without arguments reads the current scene; `part` selects one part and `lint=true` requests quality diagnostics.
- `tx` supports `checkpoint`, `rollback`, `undo`, and `reset`.
- `export` supports GLB, STEP, 3MF, STL, OBJ, SVG, PNG, and BLEND (with a local Blender bridge).
- Set `scene=true` for multi-part scene exports.

### Option 1: npm / npx server

Requires Node.js and npm access to resolve the package. No global Forma installation is required.

Generic MCP client configuration:

```json
{
  "mcpServers": {
    "forma": {
      "command": "npx",
      "args": ["-y", "-p", "forma-3d", "forma-3d-mcp"]
    }
  }
}
```

Add this entry to the MCP configuration file used by your client. The exact file location depends on the client and operating system.

### Option 2: Native Rust MCP binary

Build the workspace:

```bash
cargo build --release
```

Configure the absolute path to the `forma-mcp` executable:

```json
{
  "mcpServers": {
    "forma": {
      "command": "/absolute/path/to/MES-forma/target/release/forma-mcp",
      "args": []
    }
  }
}
```

On Windows, replace the path with the actual `forma-mcp.exe` path. Absolute paths reduce working-directory issues.

### Codex configuration

Add this to the Codex MCP TOML configuration:

```toml
[mcp_servers.forma]
command = "npx"
args = ["-y", "-p", "forma-3d", "forma-3d-mcp"]
```

For a native build:

```toml
[mcp_servers.forma]
command = "/absolute/path/to/target/release/forma-mcp"
args = []
```

### Claude Code configuration

Use the CLI:

```bash
claude mcp add forma -- npx -y -p forma-3d forma-3d-mcp
claude mcp list
```

Remove the server with:

```bash
claude mcp remove forma
```

### Cursor configuration

Add the generic JSON entry under `mcpServers` in the project or user MCP configuration. Then inspect the MCP tools panel and reload Cursor if needed.

### Test the MCP server

```bash
printf '%s\\n%s\\n' \\
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \\
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \\
  | npx -y -p forma-3d forma-3d-mcp
```

The responses should include server information and the four tools: `eval`, `inspect`, `tx`, and `export`. Restart or reload the MCP client after changing its configuration.

### Practical example 1 — Electronic enclosure

Ask the agent:

```text
Create a small electronic enclosure in Forma.

Requirements:
- Dimensions: 80 x 50 x 25 mm
- Wall thickness: 2 mm
- Open top
- Four mounting holes
- Rounded vertical corners
- Export the complete model as GLB
- Generate a four-view PNG preview
- Keep strict geometry validation enabled
```

Example `eval` tool arguments:

```json
{
  "code": "units(\"mm\")\ncase = box(80, 50, 25, z0=0) | bevel(vertical, 2, segs=3) | shell(2, open_top=true)\ncase = case | cut(cyl(2, 35), at=[(-34,-19,12), (34,-19,12), (-34,19,12), (34,19,12)])",
  "strict": true,
  "out": ["enclosure.glb", "enclosure.png"],
  "scene": true,
  "size": 512,
  "view": "quad"
}
```

This demonstrates the call shape. The actual hole orientation, wall clearances, and final geometry must be verified from the generated model.

### Practical example 2 — Inspect a model

Run lint:

```json
{
  "lint": true
}
```

Inspect a named part:

```json
{
  "part": "case"
}
```

The agent should report values such as `WT`, `NM`, volume, dimensions, and warnings. Passing mesh checks alone does not certify a design for manufacturing.

### Practical example 3 — Checkpoint and rollback

Create a checkpoint:

```json
{
  "action": "checkpoint",
  "tag": "before-mounting-changes"
}
```

Rollback:

```json
{
  "action": "rollback",
  "tag": "before-mounting-changes"
}
```

Undo the last evaluation:

```json
{
  "action": "undo"
}
```

### Practical example 4 — Export an assembly

After creating multiple named parts in the current session:

```json
{
  "paths": ["assembly.glb", "assembly.png", "assembly.svg"],
  "scene": true,
  "size": 768,
  "view": "quad"
}
```

The `export` tool exports the current session. Create the model in that session first using `eval`.

### MCP security and troubleshooting

1. **Local STDIO:** The client starts the MCP server as a child process. This does not automatically expose a network service.
2. **Executable path:** If the process cannot start, check the `npx` path or use an absolute native binary path.
3. **Node version:** The npm route requires Node.js 18 or later.
4. **Client reload:** Reload or restart the MCP client after editing its configuration.
5. **Standard output:** STDIO protocol messages use stdout; diagnostic output must not corrupt JSON-RPC responses.
6. **Logging:** `--log` and `FORMA_MCP_LOG` can write a session journal. Logs may contain code and arguments; do not publish them if they contain sensitive information.
7. **File permissions:** Ensure the server process can write to the requested output directory.
8. **Engineering safety:** `strict=true` validates mesh invariants. It does not replace stress, thermal, EMC, tolerance, or standards-compliance analysis.

## 5. More Forma-Pipe Examples

### Hole pattern plate

```forma
units("mm")
plate = box(100, 60, 5)
  | cut(cyl(4, 10), at=[(-35,-20,0), (35,-20,0), (-35,20,0), (35,20,0)])
```

### Spur gears

```forma
units("mm")
gear_a = gear(12, module=2, h=8, bore=3)
gear_b = gear(24, module=2, h=8, bore=4)
  | move(36, 0, 0)
```

The center distance is 36 mm. Verify backlash, tooth profile, rotation direction, and meshing conditions for a production design.

### Threaded geometry

```forma
units("mm")
shaft = thread(3.2, 4, 1.0, 8)
```

This creates threaded geometry; do not claim standards compliance without independently checking the thread profile and dimensions.

## 6. Units and Assemblies

The engine's default unit is meters. For mechanical parts and 3D printing, explicitly set the unit:

```forma
units("mm")
```

Supported units include `m`, `cm`, `mm`, `um`, `in`, and `ft`.

For assemblies:
- Give each final part a meaningful name.
- Prefix temporary mesh helpers with `_` to keep them out of the final parts list.
- Use `scene=true` or `--scene` for complete scene exports.
- Validate with strict evaluation and `inspect` before delivery.

## 7. Repository Structure

| Path | Purpose |
|---|---|
| `crates/` | Rust crates and geometry kernel |
| `bin/` | CLI and Node/WASM MCP server |
| `lib/` | WASM and JavaScript interfaces |
| `docs/` | Tutorials, API references, and architecture docs |
| `assets/` | Images and sample models |
| `bench/` | Tests, benchmarks, and evaluation tools |
| `contribute/` | Development proposals and notes |
| `Images/` | MES visual identity assets |
| `SKILL.md` | Agent skill for Forma |
| `AGENTS.md` | Coding-agent instructions |
| `ROADMAP.md` | Project roadmap |

## 8. Testing and Quality Checks

Run npm package tests:

```bash
npm test
```

Build and test the native workspace:

```bash
cargo build --release
cargo test --workspace
```

For benchmark dependencies and individual scripts, read [bench/README.md](bench/README.md). Full benchmark runs may require Python packages, Blender, or API credentials for LLM evaluation services.

## 9. Further Documentation

| Topic | Guide |
|---|---|
| Documentation index | [docs/README.md](docs/README.md) |
| Agent setup | [docs/agent-setup.md](docs/agent-setup.md) |
| AI agent and MCP connection | [connect-ai-agents.md](docs/how-to/connect-ai-agents.md) |
| MCP and API reference | [apis.md](docs/reference/apis.md) |
| CLI reference | [cli.md](docs/reference/cli.md) |
| First-part tutorial | [first-part.md](docs/tutorials/first-part.md) |
| Units and formats | [language-and-formats.md](docs/reference/language-and-formats.md) |
| HTTP and Docker deployment | [deploy-http-server.md](docs/how-to/deploy-http-server.md) |
| Contributing | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Roadmap | [ROADMAP.md](ROADMAP.md) |

## 10. Repository Branches

- `main`: Main branch and public documentation baseline.
- `chore/w4-gemini4-defaults`: Work related to W4/Gemini 4 defaults; consult that branch's commit history for exact changes.
- `fix/audit-hardening`: Audit-related fixes and hardening; consult that branch's commit history for exact changes.

Keep each branch's README synchronized with its own code. Features available only in one branch must not be presented as confirmed features of another branch.

## 11. Upstream Attribution and License

This repository is forked from [Forma](https://github.com/wrong-nebula/forma).

- Upstream developer: [Nebula / wrong-nebula](https://github.com/wrong-nebula)
- Package: `forma-3d`
- Upstream version reviewed for this documentation: `0.4.5`
- License: **GNU GPL v3.0 or later**
- License file: [LICENSE](LICENSE)

When redistributing modified versions, comply with GPL requirements, preserve legal notices, and provide the corresponding source code. MES-specific changes should be identified with clear descriptions, dates, and commits.

## MES Example Projects

Two editable starter models are available under `examples/`:

- [Electronic enclosure](examples/mes-electronics-enclosure/README.md): an 80 × 50 × 25 mm starter shell with illustrative mounting locations.
- [Mounting plate](examples/mes-mounting-plate/README.md): a hole-pattern plate authored in millimeters.

Run each example's README commands to generate GLB, PNG, and SVG files. Actual engine-rendered preview images are not committed in this change; do not present conceptual artwork as a verified Forma render before running and reviewing the model.

## 12. Prepared and Maintained By

**Memar Electronic Sanat (MES)**  
*Your partner on the path to designing and building reliable circuits.*

- GitHub: [MEMAR-ELECTRONIC-SANAT](https://github.com/MEMAR-ELECTRONIC-SANAT)
- Telegram: [@Memar_Electronic](https://t.me/Memar_Electronic)
- Instagram: [Memar.Electronic](https://www.instagram.com/Memar.Electronic)
- Email: [Memari.h@gmail.com](mailto:Memari.h@gmail.com)

<p align="center">
  <img src="Images/GitHub-Assets/MES_Animated_Logo_640x480.svg" width="150" alt="MES Animated Logo">
</p>
