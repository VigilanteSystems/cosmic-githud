# Specification: About Support Links

## Source (Strichmaennchen3D/website/index.html)
- Buy Me a Coffee: https://www.buymeacoffee.com/vigilantesystems
- Ko-fi: https://ko-fi.com/vigilantesystems
- PayPal: https://www.paypal.com/donate/?hosted_button_id=XCEBBRR9CZ8A4
- Personal: VigilanteSystems, https://www.vigilantesystems.de
- Icons: inline 24x24 SVG paths for each brand in the page.

## Requirements
1. About card keeps centered content.
2. Show byline "Made by VigilanteSystems" with a link to the website.
3. Show three support actions with their brand icon + label:
   Buy me a coffee, Ko-fi, PayPal.
4. Clicking opens the URL in the default browser (`xdg-open`, `gio open` fallback).
5. Icons embedded via `include`-free static SVG bytes, symbolic-tinted by theme.

## Non-goals
- No network code beyond spawning the opener.
