# waraq-icons

The shared icon set for all Waraq apps: one drawing per command, the same everywhere.
Coloured office-style icons with soft top-left light, hand-drawn at 16, 20 and 24 px
(the large ribbon buttons paste, table, picture, chart, shape and comment also at 32 px).
Light and dark themes are separate files with the colours already resolved.
No dependencies, no `unsafe`.

```rust
use waraq_icons::{svg, info, Theme};

let rtl = true;                                   // the app layout is right-to-left
let s = svg("undo", 20, Theme::Dark, rtl).unwrap(); // SVG text, 20 px square
let name = info("undo").unwrap().ar;              // Arabic command name
```

API (all in the crate root):

| item | meaning |
|---|---|
| `svg(id, size, theme, rtl) -> Option<String>` | the icon as SVG text. A size without a hand-drawn version uses the 24 px master scaled. With `rtl` true, direction-sensitive icons are mirrored. |
| `info(id) -> Option<IconInfo>` | `id`, `ar`, `en`, `directional` |
| `all() -> impl Iterator<Item = IconInfo>` | every icon |
| `native_size(id, size) -> Option<u16>` | which hand-drawn size answers a request (16, 20, 24 or 32) |
| `Theme::{Light, Dark}` | appearance |

Colour roles: blue documents and primary actions, green data and add, orange media and shapes,
red delete and cut, purple filter and design, yellow notes and highlight, blue-grey settings and metal.
Edges are a soft blue-grey, never black.

Adding an icon: draw 16, 20 and 24 px versions in the same style, keep ids lowercase with underscores,
and regenerate the `svg/` files and `src/table.rs` with the Waraq icon tool.

Gradient ids inside each SVG come from the icon id; do not inline two themes of one icon into the same document.

## Icons

| id | Arabic | English | mirrors in RTL |
|---|---|---|---|
| `new` | جديد | New |  |
| `open` | فتح | Open |  |
| `save` | حفظ | Save |  |
| `print` | طباعة | Print |  |
| `undo` | تراجع | Undo | yes |
| `redo` | إعادة | Redo | yes |
| `cut` | قص | Cut |  |
| `copy` | نسخ | Copy |  |
| `paste` | لصق | Paste |  |
| `bold` | غامق | Bold |  |
| `italic` | مائل | Italic |  |
| `underline` | تسطير | Underline |  |
| `align_start` | محاذاة للبداية | Align start | yes |
| `bullets` | تعداد نقطي | Bullets | yes |
| `numbering` | ترقيم | Numbering | yes |
| `table` | جدول | Table |  |
| `picture` | صورة | Picture |  |
| `shape` | شكل | Shape |  |
| `chart` | مخطط | Chart |  |
| `link` | رابط | Link |  |
| `comment` | تعليق | Comment |  |
| `find` | بحث | Find |  |
| `delete` | حذف | Delete |  |
| `settings` | إعدادات | Settings |  |
| `share` | مشاركة | Share | yes |
| `filter` | تصفية | Filter |  |
| `sort` | ترتيب | Sort | yes |
| `font_color` | لون الخط | Font color |  |
| `highlight` | تمييز | Highlight |  |
| `calendar` | تاريخ | Date |  |
| `clear_format` | مسح التنسيق | Clear formatting |  |
| `close` | إغلاق | Close |  |
| `check` | تم | Done |  |
| `add` | إضافة | Add |  |
| `remove` | إزالة | Remove |  |
| `info` | معلومات | Info |  |
| `warning` | تنبيه | Warning |  |
| `star` | نجمة | Star |  |
| `bookmark` | إشارة مرجعية | Bookmark |  |
| `pin` | تثبيت | Pin |  |
| `lock` | قفل | Lock |  |
| `zoom_in` | تكبير | Zoom in |  |
| `zoom_out` | تصغير | Zoom out |  |
| `spelling` | تدقيق إملائي | Spelling |  |
| `sum` | مجموع | Sum |  |
| `columns` | أعمدة | Columns |  |
| `textbox` | مربع نص | Text box |  |
| `home` | الرئيسية | Home |  |
| `refresh` | تحديث | Refresh |  |
| `update` | تحديث البرنامج | Update |  |
| `update_ready` | تحديث جاهز | Update ready |  |
| `update_checking` | جارٍ التحقق من التحديث | Checking for updates |  |
| `edit` | تحرير | Edit |  |
| `eye` | عرض | View |  |
| `align_center` | توسيط | Align center |  |
| `align_end` | محاذاة للنهاية | Align end | yes |
| `justify` | ضبط | Justify |  |
| `indent` | زيادة المسافة البادئة | Increase indent | yes |
| `outdent` | إنقاص المسافة البادئة | Decrease indent | yes |
| `download` | تنزيل | Download |  |
| `upload` | رفع | Upload |  |
| `new_folder` | مجلد جديد | New folder |  |
| `history` | السجل | History |  |
| `page_setup` | إعداد الصفحة | Page setup |  |

## The update control

`update` (grey: nothing to do), `update_ready` (blue: an update is ready; draw a small count badge in the corner of the control
when there is more than one) and `update_checking` (a three-quarter ring; the app turns it while checking). The same three states
for egui programs are drawn by `waraq-save-prompt::controls::update_icon`; for web pages and C# shells use `web/waraq-update.js`.
