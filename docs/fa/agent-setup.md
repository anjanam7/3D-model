<div dir="rtl" align="right">

# راه‌اندازی Forma توسط عامل هوش مصنوعی

این Runbook برای Agent دارای دسترسی Shell تهیه شده است. Agent باید پیش از نصب یا تغییر تنظیمات، وضعیت سیستم را بررسی کند و برای تغییر فایل‌های پیکربندی کاربر اجازه بگیرد.

## اصول ایمنی

- بدون اجازه، فایل‌های پروفایل Shell یا تنظیمات Claude، Cursor و Codex را تغییر ندهید.
- Node.js، Rust، Cargo یا ابزارهای سیستمی را بدون تأیید کاربر نصب نکنید.
- فایل‌های آزمایشی را در پوشه موقت نگه دارید.
- در صورت شکست آزمون Strict، خطا را گزارش کنید؛ از `--no-strict` برای پنهان‌کردن مشکل استفاده نکنید.

## گام ۱: انتخاب روش نصب

- **npm/WASM:** نیازمند Node.js نسخه ۱۸ یا جدیدتر؛ بدون نصب Rust.
- **Native:** نیازمند Git و Rust/Cargo؛ مناسب توسعه و دسترسی به قابلیت‌های Native.
- **اتصال:** MCP، CLI یا هر دو.
- **واحد مدل:** برای قطعات مکانیکی معمولاً `mm` انتخاب می‌شود؛ مقدار پیش‌فرض موتور متر است.

## گام ۲: بررسی ابزارهای موجود

```bash
command -v forma && forma --version || true
command -v node && node --version || true
command -v cargo && cargo --version || true
command -v git && git --version || true
```

اگر پیش‌نیازها نصب نیستند، پیش از نصب یا تغییر روش اجرا از کاربر تأیید بگیرید.

## گام ۳: اجرای npm یا Build Native

روش npm:

```bash
npx -y forma-3d --version
npx -y forma-3d spec
```

روش Native:

```bash
git clone https://github.com/MEMAR-ELECTRONIC-SANAT/MES-forma.git
cd MES-forma
cargo build --release
./target/release/forma --version
./target/release/forma spec
```

## گام ۴: اتصال MCP

برای npm:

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

برای Native، مقدار command را با مسیر مطلق `forma-mcp` جایگزین کنید. پیش از نوشتن فایل تنظیمات، قطعه دقیق تغییر را به کاربر نشان دهید و اجازه بگیرید.

## گام ۵: آزمون ارتباط

```bash
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  | npx -y -p forma-3d forma-3d-mcp
```

پاسخ دوم باید ابزارهای `eval`، `inspect`، `tx` و `export` را معرفی کند.

## گام ۶: آزمون هندسی

یک مدل کوچک را با `eval --strict` بسازید و خروجی GLB، PNG و SVG تولید کنید. کد خروجی صفر و گزارش `WT=ok`، `NM=0` و `B=0` از نشانه‌های موفقیت آزمون نمونه هستند. سپس فایل‌ها را باز کنید و اندازه و شکل را بررسی کنید.

## گزارش نهایی Agent

گزارش باید روش نصب، نسخه و مسیر باینری، تنظیم MCP، نتیجه آزمون ارتباط، نتیجه آزمون هندسی و هر اقدامی را که هنوز منتظر تأیید یا Restart کلاینت است مشخص کند.

</div>
