# waraq-icons

The shared icon set for all Waraq apps: one drawing per command, the same everywhere.
Coloured office-style icons with soft top-left light, hand-drawn at 16, 20 and 24 px
(the large ribbon buttons, and every icon added in v1.2.0, also at 32 px).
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
| `painter` | نسخ التنسيق | Format painter |  |
| `grow` | تكبير الخط | Increase font size |  |
| `shrink` | تصغير الخط | Decrease font size |  |
| `case` | تغيير حالة الأحرف | Change case |  |
| `phonetic` | دليل لفظي | Phonetic guide |  |
| `strike` | يتوسطه خط | Strikethrough |  |
| `subscript` | منخفض | Subscript |  |
| `superscript` | مرتفع | Superscript |  |
| `charborder` | حد الأحرف | Character border |  |
| `enclose` | إحاطة الأحرف | Enclose characters |  |
| `effects` | تأثيرات النص | Text effects |  |
| `outline` | عرض المخطط التفصيلي | Outline view | yes |
| `multilevel` | قائمة متعددة المستويات | Multilevel list | yes |
| `pilcrow` | إظهار علامات الفقرات | Show paragraph marks |  |
| `text_ltr` | اتجاه من اليسار | Left-to-right text |  |
| `text_rtl` | اتجاه من اليمين | Right-to-left text |  |
| `line_spacing` | تباعد الأسطر | Line spacing | yes |
| `borders` | الحدود | Borders |  |
| `styles` | الأنماط | Styles |  |
| `replace` | استبدال | Replace |  |
| `select` | تحديد | Select |  |
| `size` | حجم الصفحة | Page size |  |
| `cover_page` | صفحة الغلاف | Cover page |  |
| `page_break` | فاصل صفحات | Page break |  |
| `canvas` | لوحة الرسم | Drawing canvas |  |
| `icons` | إدراج أيقونات | Insert icons |  |
| `smart_art` | رسم SmartArt | SmartArt |  |
| `cross_ref` | إحالة مرجعية | Cross-reference | yes |
| `quick_parts` | الأجزاء السريعة | Quick parts |  |
| `word_art` | نص مزخرف | WordArt |  |
| `drop_cap` | حرف استهلالي | Drop cap | yes |
| `signature` | سطر التوقيع | Signature line |  |
| `date_time` | التاريخ والوقت | Date and time |  |
| `object` | إدراج كائن | Insert object |  |
| `symbol` | رمز | Symbol |  |
| `position` | موضع الكائن | Object position | yes |
| `header` | الرأس | Header |  |
| `footer` | التذييل | Footer |  |
| `page_number` | رقم الصفحة | Page number |  |
| `align` | محاذاة الكائنات | Align objects | yes |
| `text_direction` | اتجاه النص | Text direction |  |
| `margins` | الهوامش | Margins |  |
| `orientation` | اتجاه الصفحة | Orientation |  |
| `breaks` | الفواصل | Breaks |  |
| `line_numbers` | أرقام الأسطر | Line numbers | yes |
| `hyphenation` | تقسيم الكلمات | Hyphenation |  |
| `fit_one_page` | ملاءمة صفحة واحدة | Fit one page |  |
| `bring_forward` | إحضار للأمام | Bring forward |  |
| `send_backward` | إرسال للخلف | Send backward |  |
| `selection_pane` | جزء التحديد | Selection pane | yes |
| `wrap_text` | التفاف النص | Wrap text |  |
| `rotate` | تدوير | Rotate |  |
| `group` | تجميع | Group objects |  |
| `toc` | جدول المحتويات | Table of contents | yes |
| `add_text` | إضافة نص | Add text | yes |
| `update_table` | تحديث الجدول | Update table |  |
| `footnote` | إدراج حاشية سفلية | Insert footnote |  |
| `endnote` | إدراج تعليق ختامي | Insert endnote |  |
| `next_footnote` | الحاشية التالية | Next footnote | yes |
| `show_notes` | إظهار الحواشي | Show notes |  |
| `researcher` | الباحث | Researcher |  |
| `citation` | نمط الاستشهاد | Citation style |  |
| `sources` | إدارة المصادر | Manage sources |  |
| `bibliography` | قائمة المراجع | Bibliography |  |
| `caption` | إدراج تسمية توضيحية | Insert caption |  |
| `table_of_figures` | جدول الأشكال | Table of figures | yes |
| `update` | تحديث النمط ليطابق | Update style to match |  |
| `index` | إدراج فهرس | Insert index | yes |
| `mark_entry` | وضع علامة فهرس | Mark index entry | yes |
| `table_of_authorities` | جدول المصادر القانونية | Table of authorities |  |
| `mark_citation` | وضع علامة استشهاد | Mark citation |  |
| `add_note` | إدراج استشهاد | Insert citation |  |
| `past_citation` | لصق استشهاد | Paste citation |  |
| `doc_prefs` | تفضيلات المستند | Document preferences |  |
| `unlink_citations` | فك ربط الاستشهادات | Unlink citations |  |
| `thesaurus` | المرادفات | Thesaurus |  |
| `word_count` | عدد الكلمات | Word count | yes |
| `read_aloud` | قراءة بصوت عالٍ | Read aloud | yes |
| `accessibility` | فحص إمكانية الوصول | Check accessibility |  |
| `language` | اللغة | Language |  |
| `delete_comment` | حذف التعليق | Delete comment |  |
| `prev_comment` | التعليق السابق | Previous comment | yes |
| `next_comment` | التعليق التالي | Next comment | yes |
| `show_comments` | إظهار التعليقات | Show comments | yes |
| `track_changes` | تعقب التغييرات | Track changes |  |
| `markup` | عرض العلامات | Display for review | yes |
| `reviewing_pane` | جزء المراجعة | Reviewing pane | yes |
| `accept` | قبول التغيير | Accept change |  |
| `reject` | رفض التغيير | Reject change |  |
| `prev_change` | التغيير السابق | Previous change | yes |
| `next_change` | التغيير التالي | Next change | yes |
| `compare` | مقارنة المستندات | Compare documents |  |
| `restrict` | تقييد التحرير | Restrict editing |  |
| `block_authors` | حظر المؤلفين | Block authors |  |
| `hide_ink` | إخفاء الحبر | Hide ink |  |
| `envelope` | المغلفات | Envelopes |  |
| `labels` | الملصقات | Labels |  |
| `mail_merge` | بدء دمج المراسلات | Start mail merge |  |
| `recipients` | تحديد المستلمين | Select recipients | yes |
| `edit_recipients` | تحرير قائمة المستلمين | Edit recipient list | yes |
| `merge_field` | إدراج حقل دمج | Insert merge field |  |
| `highlight_fields` | تمييز حقول الدمج | Highlight merge fields |  |
| `address_block` | كتلة العنوان | Address block |  |
| `greeting_line` | سطر التحية | Greeting line |  |
| `rules` | قواعد الدمج | Mail merge rules |  |
| `match_fields` | مطابقة الحقول | Match fields | yes |
| `preview` | معاينة النتائج | Preview results |  |
| `first` | السجل الأول | First record | yes |
| `previous` | السجل السابق | Previous record | yes |
| `next` | السجل التالي | Next record | yes |
| `last` | السجل الأخير | Last record | yes |
| `check_errors` | البحث عن أخطاء | Check for errors |  |
| `finish` | إنهاء ودمج | Finish and merge |  |
