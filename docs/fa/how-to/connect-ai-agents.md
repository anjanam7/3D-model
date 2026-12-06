<div dir="rtl" align="right">

# راهنمای اتصال عامل‌های هوش مصنوعی به Forma

این راهنما چهار روش استفاده از Forma را توضیح می‌دهد: اتصال از طریق **MCP**، اجرای فرمان‌های CLI توسط Agent، استفاده از بسته آفلاین و محدودکردن خروجی مدل زبانی با دستور زبان GBNF.

## ۱. اتصال از طریق MCP

سرور MCP نسخه مبنا با انتقال **STDIO** و پیام‌های **JSON-RPC 2.0** کار می‌کند و چهار ابزار در اختیار کلاینت می‌گذارد: `eval`، `inspect`، `tx` و `export`.

### روش سریع با npm

پیش‌نیاز: Node.js نسخه ۱۸ یا جدیدتر. قطعه زیر را در تنظیمات MCP کلاینت قرار دهید:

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

این روش Rust را روی سیستم نصب یا کامپایل نمی‌کند؛ بسته موردنیاز از npm دریافت و اجرا می‌شود. در اولین اجرا دسترسی شبکه و npm لازم است.

### روش Native با Rust

در پوشه مخزن:

```bash
cargo build --release
```

سپس در تنظیمات کلاینت، مسیر مطلق باینری `forma-mcp` را مشخص کنید:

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

در Windows مسیر واقعی فایل `forma-mcp.exe` را وارد کنید. استفاده از مسیر مطلق از خطاهای ناشی از Working Directory جلوگیری می‌کند.

### تنظیم Codex

در فایل پیکربندی Codex، بخش زیر را اضافه کنید:

```toml
[mcp_servers.forma]
command = "npx"
args = ["-y", "-p", "forma-3d", "forma-3d-mcp"]
```

### تنظیم Claude Code

از CLI استفاده کنید:

```bash
claude mcp add forma -- npx -y -p forma-3d forma-3d-mcp
claude mcp list
```

حذف اتصال:

```bash
claude mcp remove forma
```

### تنظیم Cursor و کلاینت‌های مبتنی بر JSON

در فایل MCP پروژه یا تنظیمات کاربر، شیء JSON بخش «روش سریع با npm» را در کلید `mcpServers` قرار دهید. مسیر دقیق فایل با نسخه و سیستم‌عامل کلاینت تفاوت دارد؛ قبل از ویرایش، مستندات همان کلاینت را بررسی کنید.

### آزمون ارتباط MCP

```bash
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  | npx -y -p forma-3d forma-3d-mcp
```

پاسخ باید شامل نتیجه `initialize` و فهرست چهار ابزار باشد. پس از تغییر تنظیمات، کلاینت را Reload یا Restart کنید.

## ۲. ابزارهای MCP و کاربرد آن‌ها

| ابزار | کاربرد |
|---|---|
| `eval` | اجرای کد Forma-Pipe و ساخت یا تغییر مدل |
| `inspect` | خواندن وضعیت صحنه، ناورداهای هندسی یا مشخصات یک موضوع |
| `tx` | ایجاد Checkpoint، بازگشت، Undo یا Reset |
| `export` | صدور مدل یا پیش‌نمایش از Session جاری |

### نمونه ساخت مدل با eval

درخواست پیشنهادی به Agent:

```text
Create an 80 x 50 x 25 mm electronic enclosure.
Use 2 mm walls, an open top, four mounting holes,
rounded vertical corners, and strict geometry validation.
Export the complete scene as GLB and a quad-view PNG.
```

الگوی ورودی ابزار:

```json
{
  "code": "units(\"mm\")\ncase = box(80, 50, 25, z0=0) | bevel(vertical, 2, segs=3) | shell(2, open_top=true)",
  "strict": true
}
```

این کد یک نمونه آغازین است، نه طراحی تأییدشده برای ساخت. ابعاد، جهت سوراخ‌ها، ضخامت موضعی و فاصله از دیواره باید پس از تولید مدل بررسی شوند.

### بررسی مدل

درخواست `inspect` با ورودی:

```json
{ "lint": true }
```

یا برای یک قطعه نام‌گذاری‌شده:

```json
{ "part": "case" }
```

شاخص‌های مهم شامل `WT`، `NM`، تعداد لبه‌های مرزی، حجم و ابعاد Bounding Box هستند.

### استفاده از Checkpoint

پیش از تغییر آزمایشی:

```json
{ "action": "checkpoint", "tag": "before-edit" }
```

بازگشت به وضعیت ثبت‌شده:

```json
{ "action": "rollback", "tag": "before-edit" }
```

بازگرداندن آخرین ارزیابی:

```json
{ "action": "undo" }
```

### خروجی اسمبلی

پس از ساخت قطعات نام‌گذاری‌شده در همان Session:

```json
{
  "paths": ["assembly.glb", "assembly.png", "assembly.svg"],
  "scene": true,
  "size": 768
}
```

ابزار `export` از Session فعلی خروجی می‌گیرد؛ بنابراین ابتدا باید مدل با `eval` در همان نشست ایجاد شده باشد.

## ۳. استفاده از CLI توسط Agent

اگر Agent به Terminal دسترسی دارد، الزاماً به MCP نیاز نیست. می‌تواند فایل `.forma` بسازد و فرمان زیر را اجرا کند:

```bash
npx -y forma-3d eval --strict --out part.glb part.forma
```

برای دریافت نحو دقیق نسخه نصب‌شده:

```bash
npx -y forma-3d spec
npx -y forma-3d spec --topic curves
npx -y forma-3d spec --gbnf
```

کد خروجی `0` به معنی موفقیت عملیات، و کد `3` نشان‌دهنده شکست کنترل سخت‌گیرانه ناورداهای هندسی است.

## ۴. محیط آفلاین و Sandbox

برای محیط‌هایی که دسترسی خروجی به اینترنت ندارند، می‌توان بسته Sandbox لینوکس را از GitHub Releases دریافت کرد. این بسته شامل باینری ایستا، `sandbox/forma.py` و `SKILL.md` است. معماری فایل باید با محیط اجرا (مانند `x86_64` یا `aarch64`) مطابقت داشته باشد.

## ۵. GBNF برای مدل‌های زبانی محلی

برای تولید خروجی نحوی معتبر با `llama.cpp`، `vLLM` یا `XGrammar`:

```bash
npx -y forma-3d spec --gbnf > forma_pipe.gbnf
```

سپس فایل دستور زبان را به سامانه تولید متن بدهید. GBNF نحو را محدود می‌کند؛ اما صحت هندسی مدل باید جداگانه با اجرای Forma بررسی شود.

## ۶. امنیت و نکات عملیاتی

1. MCP فعلی از STDIO استفاده می‌کند و به‌خودی‌خود سرویس شبکه‌ای عمومی ایجاد نمی‌کند.
2. فایل پیکربندی Agent را فقط پس از بازبینی فرمان، آرگومان‌ها و مسیرها تغییر دهید.
3. مسیر خروجی باید برای Process سرور قابل نوشتن باشد.
4. گزارش‌های Journal ممکن است کدها و آرگومان‌ها را ذخیره کنند؛ فایل گزارش را عمومی نکنید اگر حاوی اطلاعات حساس است.
5. خروجی `strict=true` جایگزین تحلیل تنش، حرارت، تلرانس، EMC یا تأییدیه ساخت نیست.

## منابع مرتبط

- [مرجع API](../reference/apis.md)
- [مرجع CLI بالادستی](https://github.com/wrong-nebula/forma/blob/main/docs/reference/cli.md)
- [راهنمای نصب Agent](../../agent-setup.md)

</div>

## ۷. اتصال به ChatGPT

**نکته سازگاری:** سرور فعلی Forma با انتقال STDIO اجرا می‌شود. ChatGPT Web اتصال مستقیم به Process محلی STDIO را نمی‌پذیرد؛ برای اتصال از یکی از مسیرهای زیر استفاده کنید:

1. **Secure MCP Tunnel:** سرور محلی `forma-mcp` را با ابزار Tunnel رسمی OpenAI در دسترس ChatGPT قرار دهید. این روش نیازی به انتشار مستقیم سرور در اینترنت عمومی ندارد، اما به تنظیم Tunnel، شناسه `tunnel_id` و مجوزهای لازم نیاز دارد.
2. **Remote MCP Server:** یک سرویس MCP سازگار با انتقال Streamable HTTP یا SSE را روی HTTPS میزبانی کنید. صرفاً اجرای `forma-server` کافی نیست؛ آن سرویس HTTP مربوط به API Forma است و به‌خودی‌خود MCP endpoint محسوب نمی‌شود. برای این مسیر باید Bridge یا پیاده‌سازی Remote MCP جداگانه ایجاد شود.

### مراحل اتصال در ChatGPT Web

1. در محیط ChatGPT به بخش **Plugins** بروید.
2. گزینه افزودن را انتخاب و **Add custom MCP server** را باز کنید.
3. نام اتصال را مثلاً `Forma MES` قرار دهید.
4. در بخش Connection، نشانی HTTPS سرور MCP یا گزینه Tunnel و شناسه Tunnel را وارد کنید.
5. روش Authentication را مطابق پیکربندی سرور تعیین کنید.
6. هشدار امنیتی را بخوانید و اتصال را ایجاد کنید.
7. Plugin/App ایجادشده را نصب کنید؛ سپس در گفت‌وگوی جدید با `@` آن را انتخاب و ابزارها را آزمایش کنید.

دسترسی به Custom MCP و سطح مجوز ابزارها به نوع حساب و سیاست Workspace وابسته است. طبق مستندات فعلی OpenAI، قابلیت کامل اتصال سفارشی برای Business و Enterprise/Edu ارائه می‌شود؛ در Pro دسترسی سفارشی محدود به ابزارهای Read/Fetch است. قبل از طراحی گردش‌کارهای نوشتنی مانند Export، دسترسی واقعی حساب و Workspace را بررسی کنید.

منابع رسمی و به‌روز:
- [اتصال سرور MCP سفارشی به ChatGPT](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt)
- [افزودن سرور MCP سفارشی](https://developers.openai.com/api/docs/guides/custom-mcp-server)
- [Secure MCP Tunnel](https://developers.openai.com/api/docs/guides/secure-mcp-tunnels)

