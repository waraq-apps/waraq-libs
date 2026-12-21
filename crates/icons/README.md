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
| `add_pen` | إضافة قلم | Add pen |  |
| `add_shape` | إضافة شكل إلى الرسم | Add shape to graphic |  |
| `align_text` | محاذاة النص | Align text |  |
| `alt_text` | نص بديل | Alt text |  |
| `arrange_all` | ترتيب الكل | Arrange all |  |
| `autofit` | احتواء تلقائي | AutoFit |  |
| `border_painter` | رسام الحدود | Border painter |  |
| `cell_align` | محاذاة الخلية | Cell alignment |  |
| `cell_margins` | هوامش الخلية | Cell margins |  |
| `change_chart_type` | تغيير نوع المخطط | Change chart type |  |
| `chart_data` | تحرير بيانات المخطط | Edit chart data |  |
| `chart_title` | عنوان المخطط | Chart title |  |
| `chevron_left` | السابق | Previous | yes |
| `chevron_right` | التالي | Next | yes |
| `colors` | ألوان السمة | Theme colors |  |
| `combine` | دمج المستندات | Combine documents | yes |
| `crop` | اقتصاص | Crop |  |
| `dark_mode` | الوضع الداكن | Dark mode |  |
| `data_labels` | تسميات البيانات | Data labels |  |
| `delete_table` | حذف من الجدول | Delete table parts |  |
| `demote` | خفض المستوى | Demote | yes |
| `design_mode` | وضع التصميم | Design mode |  |
| `distribute_cols` | توزيع الأعمدة | Distribute columns |  |
| `distribute_rows` | توزيع الصفوف | Distribute rows | yes |
| `document_template` | قالب المستند | Document template |  |
| `draft` | عرض المسودة | Draft view | yes |
| `draw` | رسم | Draw |  |
| `draw_table` | رسم جدول | Draw table |  |
| `effects_design` | تأثيرات السمة | Theme effects |  |
| `equation` | معادلة | Equation |  |
| `eraser` | ممحاة | Eraser |  |
| `export` | تصدير PDF | Export PDF | yes |
| `file` | ملف | File |  |
| `focus` | وضع التركيز | Focus mode |  |
| `folder` | مجلد | Folder |  |
| `fontdialog` | نافذة الخط / الاحتفاظ بالنص فقط | Font dialog / Keep text only |  |
| `fonts` | خطوط السمة | Theme fonts |  |
| `formula` | صيغة | Formula |  |
| `full_screen` | ملء الشاشة | Full screen |  |
| `gridlines` | عرض خطوط الشبكة | View gridlines |  |
| `help` | مساعدة | Help |  |
| `highlight_no_color` | بلا تمييز | No highlight |  |
| `immersive` | القارئ الغامر | Immersive reader |  |
| `indent_left` | المسافة البادئة قبل | Indent before | yes |
| `indent_right` | المسافة البادئة بعد | Indent after | yes |
| `ink_to_math` | الحبر إلى معادلة | Ink to math |  |
| `ink_to_shape` | الحبر إلى شكل | Ink to shape |  |
| `insert_above` | إدراج صف أعلى | Insert row above |  |
| `insert_below` | إدراج صف أسفل | Insert row below |  |
| `insert_left` | إدراج عمود يسارًا | Insert column left |  |
| `insert_right` | إدراج عمود يمينًا | Insert column right |  |
| `interface_theme` | سمة الواجهة | Interface theme |  |
| `lasso` | تحديد بالحبل | Lasso select |  |
| `launcher` | مشغّل مربع الحوار | Dialog launcher | yes |
| `legend` | وسيلة الإيضاح | Chart legend | yes |
| `macros` | وحدات الماكرو | Macros / agents |  |
| `markdown_source` | مصدر Markdown | Markdown source |  |
| `merge` | دمج الخلايا | Merge cells |  |
| `more` | المزيد | More / customize |  |
| `multiple_pages` | صفحات متعددة | Multiple pages |  |
| `new_window` | نافذة جديدة | New window |  |
| `one_page` | صفحة واحدة | One page |  |
| `outline_body` | خفض إلى نص أساسي | Demote to body text | yes |
| `outline_collapse` | طي | Collapse | yes |
| `outline_demote` | خفض المستوى | Outline demote | yes |
| `outline_down` | نقل لأسفل | Move down | yes |
| `outline_expand` | توسيع | Expand | yes |
| `outline_promote` | رفع المستوى | Outline promote | yes |
| `outline_top` | رفع إلى عنوان 1 | Promote to heading 1 | yes |
| `outline_up` | نقل لأعلى | Move up | yes |
| `page_borders` | حدود الصفحة | Page borders |  |
| `page_color` | لون الصفحة | Page color |  |
| `page_width` | بعرض الصفحة | Page width |  |
| `para_spacing` | تباعد الفقرات | Paragraph spacing | yes |
| `pen` | حد الشكل | Shape outline |  |
| `pencil` | قلم رصاص | Pencil |  |
| `print_layout` | تخطيط الطباعة | Print layout | yes |
| `promote` | رفع المستوى | Promote |  |
| `properties` | خصائص | Properties |  |
| `protect` | حماية المستند | Protect document |  |
| `read_mode` | وضع القراءة | Read mode |  |
| `recover` | استرداد المستند | Recover document |  |
| `repeat_header` | تكرار صف العنوان | Repeat header rows |  |
| `replay` | إعادة تشغيل الحبر | Ink replay |  |
| `replay_forward` | خطوة للأمام | Step forward |  |
| `replay_pause` | إيقاف مؤقت | Pause |  |
| `replay_play` | تشغيل | Play |  |
| `replay_rewind` | ترجيع | Rewind |  |
| `reset_graphic` | إعادة تعيين الرسم | Reset graphic |  |
| `row_height` | ارتفاع الصف | Row height |  |
| `ruler` | المسطرة | Ruler |  |
| `save_as` | حفظ باسم | Save as |  |
| `screenshot` | لقطة شاشة | Screenshot |  |
| `select_table` | تحديد في الجدول | Select table parts |  |
| `set_default` | تعيين كافتراضي | Set as default |  |
| `shading` | تظليل | Shading |  |
| `shape_effects` | تأثيرات الشكل | Shape effects |  |
| `side_by_side` | عرض جنبًا إلى جنب | Side by side |  |
| `side_to_side` | تنقل جانبي | Side to side paging |  |
| `smart_art_colors` | ألوان الرسم التخطيطي | Diagram colors |  |
| `smart_art_layouts` | تخطيطات الرسم | Diagram layouts |  |
| `space_after` | المسافة بعد | Space after | yes |
| `space_before` | المسافة قبل | Space before | yes |
| `split` | تقسيم النافذة | Split window |  |
| `split_cells` | تقسيم الخلايا | Split cells |  |
| `split_table` | تقسيم الجدول | Split table |  |
| `square` | إيقاف | Stop |  |
| `step_back` | الجملة السابقة | Previous sentence |  |
| `step_forward` | الجملة التالية | Next sentence |  |
| `styles_pane` | جزء الأنماط | Styles pane | yes |
| `switch_windows` | تبديل النوافذ | Switch windows |  |
| `sync_scroll` | تمرير متزامن | Synchronous scrolling |  |
| `table_style_options` | خيارات نمط الجدول | Table style options |  |
| `table_styles` | أنماط الجدول | Table styles |  |
| `text_box_link` | ربط مربعات النص | Link text boxes |  |
| `text_box_unlink` | قطع ربط مربعات النص | Unlink text boxes |  |
| `text_fill` | تعبئة النص | Text fill |  |
| `text_outline` | حد النص | Text outline |  |
| `text_pane` | جزء النص | Text pane | yes |
| `themes` | السمات | Themes |  |
| `thickness` | سماكة القلم | Ink thickness |  |
| `to_text` | تحويل الجدول إلى نص | Table to text | yes |
| `transform` | تحويل شكل النص | Text transform |  |
| `user` | الحساب | Account |  |
| `vertical` | تنقل رأسي | Vertical paging |  |
| `video` | فيديو | Online video |  |
| `watermark` | علامة مائية | Watermark |  |
| `web_layout` | تخطيط ويب | Web layout |  |
| `zoom` | تكبير/تصغير | Zoom |  |
| `zoom100` | تكبير 100% | Zoom 100% |  |
| `cc_rich_text` | عنصر نص منسق | Rich text control |  |
| `cc_plain_text` | عنصر نص عادي | Plain text control | yes |
| `cc_picture` | عنصر صورة | Picture control |  |
| `cc_gallery` | عنصر معرض الأجزاء | Building block control |  |
| `cc_check_box` | عنصر خانة اختيار | Check box control |  |
| `cc_combo_box` | عنصر مربع تحرير وسرد | Combo box control |  |
| `cc_drop_down` | عنصر قائمة منسدلة | Drop-down list control | yes |
| `cc_date` | عنصر منتقي التاريخ | Date picker control | yes |
| `cc_repeat` | عنصر مقطع متكرر | Repeating section control |  |
| `shape_line` | خط | Line |  |
| `shape_arrow` | سهم | Arrow |  |
| `shape_rectangle` | مستطيل | Rectangle |  |
| `shape_rounded_rectangle` | مستطيل مستدير الزوايا | Rounded rectangle |  |
| `shape_ellipse` | شكل بيضاوي | Ellipse |  |
| `shape_triangle` | مثلث | Triangle |  |
| `shape_diamond` | معين | Diamond |  |
| `shape_star` | نجمة | Star |  |
| `shape_heart` | قلب | Heart |  |
| `shape_straight_connector` | موصل مستقيم | Straight connector |  |
| `shape_straight_arrow_connector` | موصل سهم مستقيم | Straight arrow connector |  |
| `shape_elbow_connector` | موصل مرفقي | Elbow connector |  |
| `shape_elbow_arrow_connector` | موصل سهم مرفقي | Elbow arrow connector |  |
| `shape_curved_connector` | موصل منحنٍ | Curved connector |  |
| `shape_curved_arrow_connector` | موصل سهم منحنٍ | Curved arrow connector |  |
| `border_all` | كل الحدود | All Borders |  |
| `border_none` | بلا حدود | No Border |  |
| `border_outside` | حدود خارجية | Outside Borders |  |
| `border_thick` | حد خارجي سميك | Thick Outside Border |  |
| `align_top` | محاذاة لأعلى | Top Align |  |
| `align_middle` | محاذاة للوسط | Middle Align |  |
| `align_bottom` | محاذاة لأسفل | Bottom Align |  |
| `currency` | عملة | Currency Format |  |
| `percent` | نسبة مئوية | Percent Style |  |
| `comma` | فاصلة الآلاف | Comma Style |  |
| `dec_inc` | زيادة المنازل العشرية | Increase Decimal |  |
| `dec_dec` | إنقاص المنازل العشرية | Decrease Decimal |  |
| `cond_format` | تنسيق شرطي | Conditional Formatting | yes |
| `format_table` | تنسيق كجدول | Format as Table | yes |
| `cell_styles` | أنماط الخلايا | Cell Styles | yes |
| `insert` | إدراج خلايا | Insert Cells | yes |
| `format` | تنسيق الخلايا | Format Cells | yes |
| `fill_down` | تعبئة لأسفل | Fill Down |  |
| `chevron` | سهم لأسفل | Drop Down |  |
| `pivot_table` | جدول محوري | PivotTable | yes |
| `chart_bar` | مخطط أعمدة | Column Chart |  |
| `chart_line` | مخطط خطي | Line Chart |  |
| `chart_pie` | مخطط دائري | Pie Chart |  |
| `chart_scatter` | مخطط مبعثر | Scatter Chart |  |
| `sparkline` | خط مصغر | Sparkline |  |
| `button` | زر | Button Control |  |
| `slider` | شريط تمرير | Scroll Bar Control |  |
| `spin` | زر دوار | Spin Button |  |
| `paper` | حجم الورق | Paper Size |  |
| `print_area` | ناحية الطباعة | Print Area |  |
| `sheet` | ورقة | Sheet |  |
| `sheet_rtl` | ورقة من اليمين لليسار | Sheet Right-to-Left |  |
| `fn_book` | مكتبة الدوال | Function Library | yes |
| `name` | إدارة الأسماء | Name Manager | yes |
| `trace` | تتبع السابقات | Trace Precedents | yes |
| `calc` | الحساب | Calculate |  |
| `sort_desc` | فرز تنازلي | Sort Z to A | yes |
| `duplicates` | إزالة التكرارات | Remove Duplicates | yes |
| `text_columns` | نص إلى أعمدة | Text to Columns | yes |
| `validation` | التحقق من صحة البيانات | Data Validation |  |
| `subtotal` | الإجمالي الفرعي | Subtotal | yes |
| `hide_detail` | إخفاء التفاصيل | Hide Detail |  |
| `note` | ملاحظة | Note |  |
| `normal` | عادي | Normal View | yes |
| `freeze` | تجميد الأجزاء | Freeze Panes | yes |
| `relative` | مراجع نسبية | Relative References | yes |
| `back` | رجوع | Back | yes |
| `key` | الترخيص | Licence Key |  |
| `keyboard` | لوحة المفاتيح | Keyboard |  |
| `sheet_list` | كل الأوراق | All Sheets | yes |
| `book` | مصنف | Workbook | yes |
| `page_count` | عدد الصفحات | Number of Pages |  |
| `clock` | الوقت | Time |  |
| `file_name` | اسم الملف | File Name |  |
| `quick_analysis` | تحليل سريع | Quick Analysis | yes |
| `collapse_dialog` | طي مربع المرجع | Collapse Dialog |  |
| `expand_dialog` | توسيع مربع المرجع | Expand Dialog |  |
| `step` | خطوة | Step |  |
| `continue` | متابعة | Continue |  |
| `run_to` | تشغيل إلى هنا | Run to Here | yes |
| `new_slide` | شريحة جديدة | New Slide | yes |
| `layout` | تخطيط | Layout | yes |
| `reset_slide` | إعادة تعيين | Reset Slide |  |
| `section` | مقطع | Section | yes |
| `duplicate_slide` | تكرار الشريحة | Duplicate Slide | yes |
| `delete_slide` | حذف الشريحة | Delete Slide | yes |
| `hide_slide` | إخفاء الشريحة | Hide Slide |  |
| `slide` | شريحة | Slide | yes |
| `char_spacing` | تباعد الأحرف | Character Spacing |  |
| `text_shadow` | ظل النص | Text Shadow |  |
| `convert_smart_art` | تحويل إلى SmartArt | Convert to SmartArt | yes |
| `arrange` | ترتيب | Arrange |  |
| `quick_styles` | الأنماط السريعة | Quick Styles | yes |
| `shape_fill` | تعبئة الشكل | Shape Fill |  |
| `shape_outline` | مخطط الشكل | Shape Outline |  |
| `text_effects` | تأثيرات النص | Text Effects |  |
| `edit_shape` | تحرير الشكل | Edit Shape |  |
| `merge_shapes` | دمج الأشكال | Merge Shapes |  |
| `models_3d` | نماذج ثلاثية الأبعاد | 3D Models |  |
| `action` | إجراء | Action |  |
| `header_footer` | الرأس والتذييل | Header and Footer |  |
| `slide_number` | رقم الشريحة | Slide Number |  |
| `audio` | صوت | Audio |  |
| `screen_recording` | تسجيل الشاشة | Screen Recording |  |
| `cameo` | كاميرا مباشرة | Cameo |  |
| `highlighter_pen` | قلم تمييز | Highlighter Pen |  |
| `ink_to_text` | حبر إلى نص | Ink to Text |  |
| `variants` | المتغيرات | Variants | yes |
| `background_styles` | أنماط الخلفية | Background Styles | yes |
| `slide_size` | حجم الشريحة | Slide Size |  |
| `format_background` | تنسيق الخلفية | Format Background | yes |
| `design_ideas` | أفكار التصميم | Design Ideas | yes |
| `effect_options` | خيارات التأثير | Effect Options |  |
| `sound` | الصوت | Transition Sound |  |
| `duration` | المدة | Duration |  |
| `apply_to_all` | تطبيق على الكل | Apply to All | yes |
| `anim_entrance` | حركة دخول | Entrance Effect | yes |
| `anim_emphasis` | حركة تأكيد | Emphasis Effect |  |
| `anim_exit` | حركة خروج | Exit Effect | yes |
| `anim_path` | مسار الحركة | Motion Path |  |
| `animation_pane` | جزء الحركة | Animation Pane | yes |
| `trigger` | المشغّل | Trigger |  |
| `animation_painter` | ناسخ الحركة | Animation Painter | yes |
| `add_animation` | إضافة حركة | Add Animation |  |
| `play_from_start` | من البداية | From Beginning |  |
| `play_from_current` | من الشريحة الحالية | From Current Slide | yes |
| `presenter_view` | عرض المقدّم | Presenter View | yes |
| `custom_show` | عرض مخصص | Custom Show | yes |
| `set_up_show` | إعداد العرض | Set Up Show | yes |
| `rehearse_timings` | تجربة التوقيت | Rehearse Timings | yes |
| `record` | تسجيل | Record |  |
| `subtitles` | ترجمة فورية | Subtitles |  |
| `coach` | مدرب الإلقاء | Speaker Coach | yes |
| `translate` | ترجمة | Translate | yes |
| `read_only` | للقراءة فقط | Read Only | yes |
| `view_normal` | عرض عادي | Normal View | yes |
| `view_outline` | عرض المفصّل | Outline View | yes |
| `view_sorter` | فارز الشرائح | Slide Sorter | yes |
| `view_notes_page` | صفحة الملاحظات | Notes Page | yes |
| `view_reading` | طريقة عرض القراءة | Reading View |  |
| `slide_master` | الشريحة الرئيسية | Slide Master | yes |
| `handout_master` | النشرة الرئيسية | Handout Master | yes |
| `notes_master` | الملاحظات الرئيسية | Notes Master | yes |
| `guides` | خطوط التوجيه | Guides |  |
| `notes` | ملاحظات | Notes | yes |
| `fit_to_window` | ملاءمة للنافذة | Fit to Window |  |
| `grayscale` | تدرج رمادي | Grayscale |  |
| `bring_to_front` | إحضار إلى الأمام | Bring to Front |  |
| `send_to_back` | إرسال إلى الخلف | Send to Back |  |
| `ungroup` | فك التجميع | Ungroup |  |
| `align_objects` | محاذاة العناصر | Align Objects |  |
| `align_obj_left` | محاذاة لليسار | Align Objects Left |  |
| `align_obj_center` | توسيط أفقي | Align Objects Center |  |
| `align_obj_right` | محاذاة لليمين | Align Objects Right |  |
| `align_obj_top` | محاذاة لأعلى | Align Objects Top |  |
| `align_obj_middle` | توسيط رأسي | Align Objects Middle |  |
| `align_obj_bottom` | محاذاة لأسفل | Align Objects Bottom |  |
| `distribute_h` | توزيع أفقي | Distribute Horizontally |  |
| `distribute_v` | توزيع رأسي | Distribute Vertically |  |
| `rotate_left` | تدوير لليسار | Rotate Left |  |
| `rotate_right` | تدوير لليمين | Rotate Right |  |
| `flip_h` | قلب أفقي | Flip Horizontal |  |
| `flip_v` | قلب رأسي | Flip Vertical |  |
| `corrections` | تصحيحات | Corrections |  |
| `color_adjust` | اللون | Color Adjust |  |
| `artistic_effects` | تأثيرات فنية | Artistic Effects |  |
| `transparency` | الشفافية | Transparency |  |
| `compress_pictures` | ضغط الصور | Compress Pictures |  |
| `change_picture` | تغيير الصورة | Change Picture |  |
| `reset_picture` | إعادة تعيين الصورة | Reset Picture |  |
| `remove_background` | إزالة الخلفية | Remove Background |  |
| `chart_elements` | عناصر المخطط | Chart Elements |  |
| `chart_styles` | أنماط المخطط | Chart Styles |  |
| `switch_row_col` | تبديل الصفوف والأعمدة | Switch Row and Column | yes |
| `trim_media` | قص الوسائط | Trim Media |  |
| `volume` | مستوى الصوت | Volume |  |
| `loop` | تكرار | Loop |  |
| `comments_bubble` | التعليقات | Comments | yes |
| `unlock` | إلغاء القفل | Unlock |  |
| `eye_off` | إخفاء | Hide Object |  |
| `minus` | طرح | Minus |  |
| `chevron_down` | سهم لأسفل | Chevron Down |  |
| `chevron_up` | سهم لأعلى | Chevron Up |  |
| `drag_handle` | مقبض السحب | Drag Handle |  |
| `sparkle` | لمعة | Sparkle |  |
| `palette` | لوحة الألوان | Palette |  |
| `grid` | شبكة | Grid |  |
| `list` | قائمة | List | yes |
| `collapse` | طي | Collapse |  |
| `expand` | توسيع | Expand |  |
| `back_circle` | رجوع | Back | yes |
| `recent` | الأخيرة | Recent |  |
| `notes_small` | الملاحظات | Notes (status) |  |
| `comments_small` | التعليقات | Comments (status) | yes |
| `view_normal_small` | عادي | Normal (status) | yes |
| `view_sorter_small` | الفارز | Sorter (status) |  |
| `view_reading_small` | القراءة | Reading (status) |  |
| `view_show_small` | عرض الشرائح | Slide Show (status) |  |
| `fit_small` | ملاءمة | Fit (status) |  |
| `light_mode` | الوضع الفاتح | Light mode |  |
| `border_bottom` | حد سفلي | Bottom Border |  |
| `border_top` | حد علوي | Top Border |  |
| `border_left` | حد أيسر | Left Border |  |
| `border_right` | حد أيمن | Right Border |  |
| `border_inside` | حدود داخلية | Inside Borders |  |
| `border_inside_h` | حد داخلي أفقي | Inside Horizontal Border |  |
| `border_inside_v` | حد داخلي رأسي | Inside Vertical Border |  |
| `border_diag_down` | حد قطري هابط | Diagonal Down Border |  |
| `border_diag_up` | حد قطري صاعد | Diagonal Up Border |  |
| `horizontal_line` | خط أفقي | Horizontal Line |  |
| `page_size` | حجم الورق | Paper Size |  |
| `page_portrait` | اتجاه عمودي | Portrait |  |
| `page_landscape` | اتجاه أفقي | Landscape |  |
| `slide_size_standard` | شريحة قياسية (4:3) | Standard (4:3) |  |
| `slide_size_widescreen` | شاشة عريضة (16:9) | Widescreen (16:9) |  |
| `margins_normal` | هوامش عادية | Normal Margins |  |
| `margins_narrow` | هوامش ضيقة | Narrow Margins |  |
| `margins_moderate` | هوامش متوسطة | Moderate Margins |  |
| `margins_wide` | هوامش عريضة | Wide Margins |  |
| `margins_classic` | هوامش كلاسيكية | Classic Margins |  |
| `margins_mirrored` | هوامش متقابلة | Mirrored Margins |  |
| `margins_none` | بدون هوامش | No Margins |  |
| `margins_custom` | هوامش مخصصة | Custom Margins |  |
| `crop_to_shape` | اقتصاص إلى شكل | Crop to Shape |  |
| `aspect_ratio` | نسبة العرض إلى الارتفاع | Aspect Ratio |  |
| `crop_fill` | تعبئة | Fill |  |
| `crop_fit` | احتواء | Fit |  |
| `picture_border` | حد الصورة | Picture Border |  |
| `color_saturation` | تشبع الألوان | Color Saturation |  |
| `online_pictures` | صور من الإنترنت | Online Pictures |  |
| `place_in_cell` | وضع داخل الخلية | Place in Cell |  |
| `place_over_cells` | وضع فوق الخلايا | Place over Cells |  |
| `circle_invalid` | وضع دائرة حول البيانات غير الصالحة | Circle Invalid Data |  |
| `clear_validation` | مسح دوائر التحقق | Clear Validation Circles |  |
