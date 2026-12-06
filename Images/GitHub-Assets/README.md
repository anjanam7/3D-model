<div dir="rtl" align="right">

# دارایی‌های گرافیکی و هویت بصری MES

این مجموعه شامل فایل‌های SVG طراحی‌شده برای یکپارچه‌سازی ظاهر مستندات و مخازن GitHub مجموعه **معمار الکترونیک صنعت (MES)** است.

## پیش‌نمایش

### بنر اصلی
<p align="center"><img src="MES-Hero-Banner.svg" width="100%" alt="MES Hero Banner"></p>

### سربرگ بخش
<p align="center"><img src="MES-Section-Header.svg" width="100%" alt="MES Section Header"></p>

### کارت پروژه
<p align="center"><img src="MES-Project-Card.svg" width="100%" alt="MES Project Card"></p>

### نوار وضعیت
<p align="center"><img src="MES-Status-Strip.svg" width="100%" alt="MES Status Strip"></p>

### جداکننده
<p align="center"><img src="MES-Divider.svg" width="100%" alt="MES Divider"></p>

### پانوشت
<p align="center"><img src="MES-Thank-You-Footer.svg" width="100%" alt="MES Thank You Footer"></p>

## فهرست فایل‌ها

| فایل | کاربرد پیشنهادی |
|---|---|
| `MES-Divider.svg` | تفکیک بصری بخش‌ها |
| `MES-Hero-Banner.svg` | ابتدای README یا صفحه معرفی |
| `MES-Section-Header.svg` | پیش از بخش‌های مهم |
| `MES-Project-Card.svg` | معرفی خلاصه پروژه |
| `MES-Status-Strip.svg` | نمایش وضعیت یا مجموعه منابع |
| `MES-Thank-You-Footer.svg` | پایان مستندات |
| `MES_Animated_Logo_640x480.svg` | امضای متحرک MES در انتهای README |

## نمونه استفاده در README ریشه مخزن

```html
<p align="center">
  <img src="Images/GitHub-Assets/MES-Divider.svg"
       width="100%" alt="MES Divider">
</p>

<p align="center">
  <img src="Images/GitHub-Assets/MES-Hero-Banner.svg"
       width="100%" alt="MES Hero Banner">
</p>

<p align="center">
  <img src="Images/GitHub-Assets/MES_Animated_Logo_640x480.svg"
       width="140" alt="MES Animated Logo">
</p>
```

## استفاده از مسیرهای نسبی

مسیر نمونه بالا برای README واقع در ریشه مخزن است. اگر README در زیرپوشه‌ای مانند `docs/` قرار دارد، مسیر باید نسبت به همان فایل تنظیم شود؛ برای مثال:

```html
<img src="../Images/GitHub-Assets/MES-Divider.svg" alt="MES Divider">
```

## نکات فنی

- SVGها مستقل هستند و به کتابخانه JavaScript خارجی وابسته نیستند.
- انیمیشن لوگو با قابلیت‌های خود SVG پیاده‌سازی شده است؛ نحوه نمایش انیمیشن ممکن است با توجه به مرورگر یا کلاینت GitHub متفاوت باشد.
- برای دسترس‌پذیری، همیشه مقدار مناسب `alt` قرار دهید.
- از تغییر نام فایل‌ها بدون به‌روزرسانی ارجاعات README خودداری کنید.

</div>

---

# MES Visual Identity and Graphic Assets

This collection contains SVG artwork designed to keep the visual presentation of **Memar Electronic Sanat (MES)** GitHub repositories and documentation consistent.

## Previews

| Asset | Preview |
|---|---|
| Hero banner | ![MES Hero Banner](MES-Hero-Banner.svg) |
| Section header | ![MES Section Header](MES-Section-Header.svg) |
| Project card | ![MES Project Card](MES-Project-Card.svg) |
| Status strip | ![MES Status Strip](MES-Status-Strip.svg) |
| Divider | ![MES Divider](MES-Divider.svg) |
| Thank-you footer | ![MES Footer](MES-Thank-You-Footer.svg) |

## Copy-ready example for a root README

```html
<p align="center">
  <img src="Images/GitHub-Assets/MES-Divider.svg"
       width="100%" alt="MES Divider">
</p>

<p align="center">
  <img src="Images/GitHub-Assets/MES-Hero-Banner.svg"
       width="100%" alt="MES Hero Banner">
</p>

<p align="center">
  <img src="Images/GitHub-Assets/MES_Animated_Logo_640x480.svg"
       width="140" alt="MES Animated Logo">
</p>
```

For a README in a subdirectory, adjust the relative path (for example, use `../Images/...` from `docs/README.md`). Keep descriptive `alt` text and preserve the original filenames.

**MES — Memar Electronic Sanat**  
[GitHub](https://github.com/MEMAR-ELECTRONIC-SANAT) · [Telegram](https://t.me/Memar_Electronic) · [Instagram](https://www.instagram.com/Memar.Electronic)
