//! Generic sample data for every type, English and Arabic. Invented: a neighbourhood library.
//! No company, client or person names and no figures from any real document: these drive the
//! gallery previews, the golden pictures and the documentation.

/// The sample JSON (`{"kind": ..., "data": ...}`) of a type id.
pub fn json(id: &str, rtl: bool) -> &'static str {
    match (id, rtl) {
        ("kpi_cards", false) => {
            r#"{"kind": "kpi_cards", "data": {"caveat": "Sample figures, for illustration only.", "items": [{"value": "3480", "text": "visits to the library this month", "tone": "ink"}, {"value": "1926", "text": "books borrowed", "tone": "ink"}, {"value": "214", "text": "new members joined", "tone": "good"}, {"value": "86%", "text": "of loans returned on time", "tone": "good"}]}}"#
        }
        ("kpi_cards", true) => {
            r#"{"kind": "kpi_cards", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "items": [{"value": "3480", "text": "زيارة للمكتبة هذا الشهر", "tone": "ink"}, {"value": "1926", "text": "كتابًا مُستعارًا", "tone": "ink"}, {"value": "214", "text": "عضوًا جديدًا انضم", "tone": "good"}, {"value": "86%", "text": "من الإعارات أُعيدت في موعدها", "tone": "good"}]}}"#
        }
        ("stat_rows", false) => {
            r#"{"kind": "stat_rows", "data": {"caveat": "Sample figures, for illustration only.", "items": [{"value": "58%", "text": "of members borrow at least once a month", "tone": "ink"}, {"value": "6.6", "text": "books per member over the year", "tone": "good"}, {"value": "73", "text": "reading-club seats still free", "tone": "warn"}]}}"#
        }
        ("stat_rows", true) => {
            r#"{"kind": "stat_rows", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "items": [{"value": "58%", "text": "من الأعضاء يستعيرون مرة واحدة على الأقل كل شهر", "tone": "ink"}, {"value": "6.6", "text": "كتب لكل عضو خلال العام", "tone": "good"}, {"value": "73", "text": "مقعدًا ما زال شاغرًا في نادي القراءة", "tone": "warn"}]}}"#
        }
        ("split_bar", false) => {
            r#"{"kind": "split_bar", "data": {"caveat": "Sample figures, for illustration only.", "title": "Status of the 534 loans in progress", "segments": [{"value": 212, "label": "On loan", "tone": "blue"}, {"value": 143, "label": "Due this week", "tone": "warn"}, {"value": 69, "label": "Overdue", "tone": "bad"}, {"value": 74, "label": "Reserved", "tone": "sky"}, {"value": 36, "label": "Renewed", "tone": "good"}]}}"#
        }
        ("split_bar", true) => {
            r#"{"kind": "split_bar", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "title": "حالة الإعارات الجارية وعددها 534", "segments": [{"value": 212, "label": "قيد الإعارة", "tone": "blue"}, {"value": 143, "label": "تستحق هذا الأسبوع", "tone": "warn"}, {"value": 69, "label": "متأخرة", "tone": "bad"}, {"value": 74, "label": "محجوزة", "tone": "sky"}, {"value": 36, "label": "مجدّدة", "tone": "good"}]}}"#
        }
        ("h_bars", false) => {
            r#"{"kind": "h_bars", "data": {"caveat": "Sample figures, for illustration only.", "title": "Loans by category", "rows": [{"label": "Fiction", "value": 186, "text": "186 loans", "tone": ""}, {"label": "Children's books", "value": 164, "text": "164 loans", "tone": ""}, {"label": "Non-fiction", "value": 139, "text": "139 loans", "tone": ""}, {"label": "Comics and graphic novels", "value": 98, "text": "98 loans", "tone": ""}, {"label": "Audio books", "value": 73, "text": "73 loans", "tone": ""}, {"label": "Reference", "value": 51, "text": "51 loans", "tone": ""}, {"label": "Local history", "value": 29, "text": "29 loans", "tone": "muted"}, {"label": "7 other shelves", "value": 7, "text": "7 loans each", "tone": "muted"}]}}"#
        }
        ("h_bars", true) => {
            r#"{"kind": "h_bars", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "title": "الإعارات حسب الفئة", "rows": [{"label": "روايات", "value": 186, "text": "186 إعارة", "tone": ""}, {"label": "كتب الأطفال", "value": 164, "text": "164 إعارة", "tone": ""}, {"label": "كتب المعرفة", "value": 139, "text": "139 إعارة", "tone": ""}, {"label": "القصص المصورة", "value": 98, "text": "98 إعارة", "tone": ""}, {"label": "الكتب الصوتية", "value": 73, "text": "73 إعارة", "tone": ""}, {"label": "المراجع", "value": 51, "text": "51 إعارة", "tone": ""}, {"label": "التاريخ المحلي", "value": 29, "text": "29 إعارة", "tone": "muted"}, {"label": "7 رفوف أخرى", "value": 7, "text": "7 إعارات لكل رف", "tone": "muted"}]}}"#
        }
        ("stage_columns", false) => {
            r#"{"kind": "stage_columns", "data": {"caveat": "Sample figures, for illustration only.", "stages": [{"label": "Invited", "count": 560}, {"label": "Registered", "count": 428}, {"label": "Attended", "count": 351}, {"label": "Finished", "count": 273}, {"label": "Rated it", "count": 196}], "left": [{"text": "did not register"}, {"text": "registered, did not come"}, {"text": "left early"}, {"text": "finished, no rating"}]}}"#
        }
        ("stage_columns", true) => {
            r#"{"kind": "stage_columns", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "stages": [{"label": "المدعوّون", "count": 560}, {"label": "المسجَّلون", "count": 428}, {"label": "الحاضرون", "count": 351}, {"label": "أتمّوا", "count": 273}, {"label": "قيّموا", "count": 196}], "left": [{"text": "لم يسجّلوا"}, {"text": "سجّلوا ولم يحضروا"}, {"text": "غادروا مبكرًا"}, {"text": "أتمّوا دون تقييم"}]}}"#
        }
        ("treemap", false) => {
            r#"{"kind": "treemap", "data": {"caveat": "Sample figures, for illustration only.", "title": "Loans by branch", "unit": "K", "ranked": true, "items": [{"name": "Central", "value": 51.3, "note": "open 7 days"}, {"name": "Riverside", "value": 33.9, "note": "open 7 days"}, {"name": "Hillview", "value": 27.4, "note": "open 6 days"}, {"name": "Eastgate", "value": 19.6, "note": "open 6 days"}, {"name": "Oakfield", "value": 14.2, "note": "open 5 days"}, {"name": "Northside", "value": 11.7, "note": "open 5 days"}, {"name": "Harbour", "value": 8.3, "note": "open 5 days"}, {"name": "Westend", "value": 6.1, "note": "open 4 days"}, {"name": "Lakeside", "value": 4.4, "note": "open 3 days"}, {"name": "Mill Lane", "value": 2.9, "note": "open 3 days"}]}}"#
        }
        ("treemap", true) => {
            r#"{"kind": "treemap", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "title": "الإعارات حسب الفرع", "unit": "ألف", "ranked": true, "items": [{"name": "المركزي", "value": 51.3, "note": "مفتوح 7 أيام"}, {"name": "الضفة", "value": 33.9, "note": "مفتوح 7 أيام"}, {"name": "التلة", "value": 27.4, "note": "مفتوح 6 أيام"}, {"name": "الشرقي", "value": 19.6, "note": "مفتوح 6 أيام"}, {"name": "البستان", "value": 14.2, "note": "مفتوح 5 أيام"}, {"name": "الشمالي", "value": 11.7, "note": "مفتوح 5 أيام"}, {"name": "الميناء", "value": 8.3, "note": "مفتوح 5 أيام"}, {"name": "الغربي", "value": 6.1, "note": "مفتوح 4 أيام"}, {"name": "البحيرة", "value": 4.4, "note": "مفتوح 3 أيام"}, {"name": "الطاحونة", "value": 2.9, "note": "مفتوح 3 أيام"}]}}"#
        }
        ("stacked_100", false) => {
            r#"{"kind": "stacked_100", "data": {"caveat": "Sample figures, for illustration only.", "keys": [{"label": "On time", "tone": "good"}, {"label": "Late", "tone": "bad"}, {"label": "Renewed", "tone": "blue"}, {"label": "Lost", "tone": "muted"}, {"label": "Damaged", "tone": "warn"}], "heads": ["Loans", "Avg days"], "rows": [{"label": "Fiction", "counts": [162, 10, 10, 3, 1], "right": ["186", "16.4"]}, {"label": "Children's", "counts": [140, 6, 12, 2, 4], "right": ["164", "9.6"]}, {"label": "Non-fiction", "counts": [118, 12, 8, 1, 0], "right": ["139", "19.3"]}, {"label": "Audio books", "counts": [64, 4, 3, 0, 2], "right": ["73", "11.8"]}, {"label": "Comics", "counts": [82, 5, 3, 2, 6], "right": ["98", "n/a"]}]}}"#
        }
        ("stacked_100", true) => {
            r#"{"kind": "stacked_100", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "keys": [{"label": "في الموعد", "tone": "good"}, {"label": "متأخرة", "tone": "bad"}, {"label": "مجدّدة", "tone": "blue"}, {"label": "مفقودة", "tone": "muted"}, {"label": "تالفة", "tone": "warn"}], "heads": ["الإعارات", "متوسط الأيام"], "rows": [{"label": "روايات", "counts": [162, 10, 10, 3, 1], "right": ["186", "16.4"]}, {"label": "كتب الأطفال", "counts": [140, 6, 12, 2, 4], "right": ["164", "9.6"]}, {"label": "كتب المعرفة", "counts": [118, 12, 8, 1, 0], "right": ["139", "19.3"]}, {"label": "كتب صوتية", "counts": [64, 4, 3, 0, 2], "right": ["73", "11.8"]}, {"label": "قصص مصورة", "counts": [82, 5, 3, 2, 6], "right": ["98", "غير متوفر"]}]}}"#
        }
        ("stacked_count", false) => {
            r#"{"kind": "stacked_count", "data": {"caveat": "Sample figures, for illustration only.", "keys": [{"label": "Returned", "tone": "good"}, {"label": "Overdue", "tone": "bad"}, {"label": "Still out", "tone": "muted"}], "rows": [{"label": "Class 3A", "counts": [5, 1, 3], "text": "9 books, 5 returned"}, {"label": "Class 3B", "counts": [0, 0, 8], "text": "8 books, none returned"}, {"label": "Class 4A", "counts": [4, 2, 0], "text": "6 books, 4 returned"}, {"label": "Class 4B", "counts": [3, 0, 4], "text": "7 books, 3 returned"}, {"label": "Class 5A", "counts": [2, 3, 1], "text": "6 books, 2 returned"}]}}"#
        }
        ("stacked_count", true) => {
            r#"{"kind": "stacked_count", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "keys": [{"label": "أُعيدت", "tone": "good"}, {"label": "متأخرة", "tone": "bad"}, {"label": "ما زالت خارجًا", "tone": "muted"}], "rows": [{"label": "الصف 3أ", "counts": [5, 1, 3], "text": "9 كتب، أُعيد منها 5"}, {"label": "الصف 3ب", "counts": [0, 0, 8], "text": "8 كتب، لم يُعَد أيٌّ منها"}, {"label": "الصف 4أ", "counts": [4, 2, 0], "text": "6 كتب، أُعيد منها 4"}, {"label": "الصف 4ب", "counts": [3, 0, 4], "text": "7 كتب، أُعيد منها 3"}, {"label": "الصف 5أ", "counts": [2, 3, 1], "text": "6 كتب، أُعيد منها 2"}]}}"#
        }
        ("waffle", false) => {
            r#"{"kind": "waffle", "data": {"caveat": "Sample figures, for illustration only.", "outlined": 5, "outlined_label": "Asked for a second copy", "per_row": 10, "groups": [{"count": 29, "tone": "blue", "label": "Finished the book"}, {"count": 9, "tone": "warn", "label": "Half read"}, {"count": 8, "tone": "muted", "label": "Not started"}]}}"#
        }
        ("waffle", true) => {
            r#"{"kind": "waffle", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "outlined": 5, "outlined_label": "طلبوا نسخة ثانية", "per_row": 10, "groups": [{"count": 29, "tone": "blue", "label": "أنهوا الكتاب"}, {"count": 9, "tone": "warn", "label": "قرؤوا نصفه"}, {"count": 8, "tone": "muted", "label": "لم يبدؤوا"}]}}"#
        }
        ("status_table", false) => {
            r#"{"kind": "status_table", "data": {"caveat": "Sample figures, for illustration only.", "heads": ["Task", "Status", "Note"], "rows": [{"action": "Label every reading-room shelf", "status": "Done", "tone": "good", "evidence": "All six rooms finished"}, {"action": "Replace the entrance door sensor", "status": "Done", "tone": "good", "evidence": "Tested twice in March"}, {"action": "Update the opening-hours sign", "status": "In progress", "tone": "warn", "evidence": "Draft approved, print pending"}, {"action": "Move the atlas collection upstairs", "status": "In progress", "tone": "warn", "evidence": "Two of five shelves moved"}, {"action": "Install the new returns locker", "status": "Not yet", "tone": "bad", "evidence": "Waiting for the supplier"}]}}"#
        }
        ("status_table", true) => {
            r#"{"kind": "status_table", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "heads": ["المهمة", "الحالة", "ملاحظة"], "rows": [{"action": "وضع ملصق على كل رف في قاعات القراءة", "status": "تم", "tone": "good", "evidence": "اكتملت القاعات الست"}, {"action": "استبدال حسّاس باب المدخل", "status": "تم", "tone": "good", "evidence": "جُرِّب مرتين في مارس"}, {"action": "تحديث لافتة ساعات الدوام", "status": "قيد التنفيذ", "tone": "warn", "evidence": "اعتُمدت المسودة والطباعة معلّقة"}, {"action": "نقل مجموعة الأطالس إلى الطابق العلوي", "status": "قيد التنفيذ", "tone": "warn", "evidence": "نُقل رفّان من خمسة"}, {"action": "تركيب خزانة الإعادة الجديدة", "status": "لم يبدأ", "tone": "bad", "evidence": "بانتظار المورّد"}]}}"#
        }
        ("quarter_tiles", false) => {
            r#"{"kind": "quarter_tiles", "data": {"caveat": "Sample figures, for illustration only.", "summary": "Winter was the busiest term, with about two fifths of the year's guests.", "tiles": [{"period": "Q1", "headline": "3 workshops", "value": "114 guests", "bullets": ["Opening week was fully booked"], "tone": "blue"}, {"period": "Q2", "headline": "9 events", "value": "392 guests", "bullets": ["Author talk in the main hall", "Two sewing mornings", "Story hour moved to Saturdays"], "tone": "blue"}, {"period": "Q3", "headline": "5 workshops", "value": "177 guests", "bullets": ["Summer reading challenge", "Teen film club started"], "tone": "blue"}, {"period": "Q4", "headline": "7 events", "value": "485 guests", "bullets": ["Winter book fair", "Late opening on Thursdays"], "tone": "good"}]}}"#
        }
        ("quarter_tiles", true) => {
            r#"{"kind": "quarter_tiles", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "summary": "كان الشتاء أكثر الفصول ازدحامًا، بنحو خُمسين من ضيوف العام.", "tiles": [{"period": "الربع الأول", "headline": "3 ورش", "value": "114 ضيفًا", "bullets": ["أسبوع الافتتاح كان محجوزًا بالكامل"], "tone": "blue"}, {"period": "الربع الثاني", "headline": "9 فعاليات", "value": "392 ضيفًا", "bullets": ["أمسية مع مؤلف في القاعة الرئيسة", "صباحان للأشغال اليدوية", "نُقلت ساعة القصة إلى أيام السبت"], "tone": "blue"}, {"period": "الربع الثالث", "headline": "5 ورش", "value": "177 ضيفًا", "bullets": ["تحدّي القراءة الصيفي", "بدأ نادي أفلام المراهقين"], "tone": "blue"}, {"period": "الربع الرابع", "headline": "7 فعاليات", "value": "485 ضيفًا", "bullets": ["معرض الكتاب الشتوي", "دوام ممتد مساءً أيام الخميس"], "tone": "good"}]}}"#
        }
        ("scenario_cards", false) => {
            r#"{"kind": "scenario_cards", "data": {"caveat": "Sample figures, for illustration only.", "cards": [{"title": "Keep current hours", "assumption": "Open 6 days, closing at 5 pm", "tone": "muted", "numbers": [{"value": "3480", "text": "visits a month"}, {"value": "214", "text": "new members a month"}]}, {"title": "Open on Sundays", "assumption": "Open 7 days, same hours", "tone": "blue", "numbers": [{"value": "3860", "text": "visits a month"}, {"value": "223", "text": "new members a month"}]}, {"title": "Late close on Thursdays", "assumption": "Open until 8 pm once a week", "tone": "good", "numbers": [{"value": "3710", "text": "visits a month"}, {"value": "220", "text": "new members a month"}]}]}}"#
        }
        ("scenario_cards", true) => {
            r#"{"kind": "scenario_cards", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "cards": [{"title": "إبقاء ساعات الدوام", "assumption": "مفتوح 6 أيام ويُغلق عند الخامسة مساءً", "tone": "muted", "numbers": [{"value": "3480", "text": "زيارة في الشهر"}, {"value": "214", "text": "عضوًا جديدًا في الشهر"}]}, {"title": "الفتح أيام الأحد", "assumption": "مفتوح 7 أيام بالساعات نفسها", "tone": "blue", "numbers": [{"value": "3860", "text": "زيارة في الشهر"}, {"value": "223", "text": "عضوًا جديدًا في الشهر"}]}, {"title": "إغلاق متأخر أيام الخميس", "assumption": "مفتوح حتى الثامنة مساءً مرة في الأسبوع", "tone": "good", "numbers": [{"value": "3710", "text": "زيارة في الشهر"}, {"value": "220", "text": "عضوًا جديدًا في الشهر"}]}]}}"#
        }
        ("numbered_points", false) => {
            r#"{"kind": "numbered_points", "data": {"caveat": "Sample figures, for illustration only.", "items": [{"lead": "Weekends fill first.", "text": "Saturday brings 29% of the week's visits, and the study desks are full by noon.", "tone": ""}, {"lead": "Mornings are quiet.", "text": "Only 1 visit in 5 happens before noon; the reading rooms stay half empty.", "tone": ""}, {"lead": "Families stay longest.", "text": "A visit with children lasts twice as long as a visit alone.", "tone": ""}, {"lead": "One shelf does a lot of work.", "text": "Fiction is the most borrowed category, at about a quarter of all loans.", "tone": ""}, {"lead": "Reminders work.", "text": "Members who get a message return their books 3 days sooner.", "tone": ""}]}}"#
        }
        ("numbered_points", true) => {
            r#"{"kind": "numbered_points", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "items": [{"lead": "عطلة الأسبوع تمتلئ أولًا.", "text": "يوم السبت يستقطب 29% من زيارات الأسبوع، وتمتلئ مقاعد الدراسة قبل الظهر.", "tone": ""}, {"lead": "الصباح هادئ.", "text": "زيارة واحدة من كل 5 تحدث قبل الظهر، وتبقى قاعات القراءة نصف فارغة.", "tone": ""}, {"lead": "العائلات تمكث أطول.", "text": "الزيارة مع الأطفال تدوم ضعف الزيارة المنفردة.", "tone": ""}, {"lead": "رفّ واحد يؤدي عملًا كبيرًا.", "text": "الروايات هي الفئة الأكثر استعارةً، بنحو ربع الإعارات كلها.", "tone": ""}, {"lead": "التذكير يُجدي.", "text": "الأعضاء الذين يصلهم تنبيه يُعيدون كتبهم أبكر بثلاثة أيام.", "tone": ""}]}}"#
        }
        ("decisions", false) => {
            r#"{"kind": "decisions", "data": {"caveat": "Sample figures, for illustration only.", "kicker": "NEXT STEPS", "title": "Choices for the library board", "decisions": ["Approve Sunday opening for a six-month trial.", "Buy two more reading lamps for every branch.", "Move story hour to the quiet morning slot.", "Ask volunteers to scan the old card catalogue.", "Review the visitor survey again each term."], "conclusion": "Small, steady changes every term will do more than one large project."}}"#
        }
        ("decisions", true) => {
            r#"{"kind": "decisions", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "kicker": "الخطوات التالية", "title": "قرارات مطلوبة من مجلس المكتبة", "decisions": ["اعتماد الفتح أيام الأحد لتجربة مدتها ستة أشهر.", "شراء مصباحَي قراءة إضافيين لكل فرع.", "نقل ساعة القصة إلى فترة الصباح الهادئة.", "دعوة المتطوعين إلى مسح فهرس البطاقات القديم.", "مراجعة استبيان الزوار في كل فصل."], "conclusion": "تغييرات صغيرة ومنتظمة في كل فصل تفيد أكثر من مشروع كبير واحد."}}"#
        }
        ("callout_band", false) => {
            r#"{"kind": "callout_band", "data": {"caveat": "Sample figures, for illustration only.", "label": "WHAT IT MEANS", "text": "About half of our visitors come for the study desks, not the books. Eight more desks in the quiet room would serve them without moving a single shelf.", "tone": "good"}}"#
        }
        ("callout_band", true) => {
            r#"{"kind": "callout_band", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "label": "ما يعنيه ذلك", "text": "نحو نصف زوارنا يأتون لمقاعد الدراسة لا للكتب. ثمانية مقاعد إضافية في القاعة الهادئة تخدمهم دون نقل أي رفّ.", "tone": "good"}}"#
        }
        ("status_dots", false) => {
            r#"{"kind": "status_dots", "data": {"caveat": "Sample figures, for illustration only.", "rows": [{"item": "Put the new-books list online", "owner": "Web team", "status": "done", "note": "Live since March"}, {"item": "Answer messages within a day", "owner": "Front desk", "status": "partly", "note": "Met on weekdays; weekends slower"}, {"item": "Check every shelf label", "owner": "Floor staff", "status": "none", "note": "Not started"}, {"item": "Offer large-print copies", "owner": "Lending", "status": "partly", "note": "Ordered; half have arrived"}, {"item": "Publish the term calendar", "owner": "Events", "status": "done", "note": "Posted in all branches"}]}}"#
        }
        ("status_dots", true) => {
            r#"{"kind": "status_dots", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "rows": [{"item": "نشر قائمة الكتب الجديدة على الإنترنت", "owner": "فريق الموقع", "status": "done", "note": "منشورة منذ مارس"}, {"item": "الرد على الرسائل خلال يوم", "owner": "مكتب الاستقبال", "status": "partly", "note": "يتحقق في أيام الأسبوع ويتأخر في العطلة"}, {"item": "مراجعة ملصق كل رفّ", "owner": "موظفو القاعات", "status": "none", "note": "لم يبدأ"}, {"item": "توفير نسخ بخط كبير", "owner": "قسم الإعارة", "status": "partly", "note": "طُلبت ووصل نصفها"}, {"item": "نشر تقويم الفصل", "owner": "قسم الفعاليات", "status": "done", "note": "عُلِّق في كل الفروع"}]}}"#
        }
        ("status_pills", false) => {
            r#"{"kind": "status_pills", "data": {"caveat": "Sample figures, for illustration only.", "rows": [{"name": "Reading club A", "sub": "Tuesdays, 9 members", "note": "Next meeting on 4 March", "pill": "OPEN", "tone": "blue"}, {"name": "Reading club B", "sub": "Thursdays, 6 members", "note": "All seats taken", "pill": "FULL", "tone": "good"}, {"name": "Chess for beginners", "sub": "Saturdays, 6 members", "note": "Three people waiting", "pill": "WAITLIST", "tone": "warn"}, {"name": "Poetry evening", "sub": "One night, 52 seats", "note": "Doors open in April", "pill": "STARTING", "tone": "teal"}, {"name": "Winter sewing class", "sub": "Mondays, 8 members", "note": "Ended on 2 February", "pill": "CLOSED", "tone": "muted"}]}}"#
        }
        ("status_pills", true) => {
            r#"{"kind": "status_pills", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "rows": [{"name": "نادي القراءة أ", "sub": "أيام الثلاثاء، 9 أعضاء", "note": "الاجتماع القادم في 4 مارس", "pill": "مفتوح", "tone": "blue"}, {"name": "نادي القراءة ب", "sub": "أيام الخميس، 6 أعضاء", "note": "اكتملت المقاعد", "pill": "مكتمل", "tone": "good"}, {"name": "الشطرنج للمبتدئين", "sub": "أيام السبت، 6 أعضاء", "note": "ثلاثة بالانتظار", "pill": "قائمة انتظار", "tone": "warn"}, {"name": "أمسية شعرية", "sub": "ليلة واحدة، 52 مقعدًا", "note": "يُفتح الباب في أبريل", "pill": "قريبًا", "tone": "teal"}, {"name": "حصة الأشغال الشتوية", "sub": "أيام الاثنين، 8 أعضاء", "note": "انتهت في 2 فبراير", "pill": "مغلق", "tone": "muted"}]}}"#
        }
        ("timeline", false) => {
            r#"{"kind": "timeline", "data": {"caveat": "Sample figures, for illustration only.", "span_days": 58, "ticks": [{"day": 0, "label": "Mar"}, {"day": 31, "label": "Apr"}], "events": [{"day": 2, "label": "3 Mar", "name": "Poster", "detail": "printed", "done": true}, {"day": 8, "label": "9 Mar", "name": "Sign-up", "detail": "opens", "done": true}, {"day": 28, "label": "29 Mar", "name": "Author talk", "detail": "main hall"}, {"day": 35, "label": "5 Apr", "name": "Book swap", "detail": "all branches"}, {"day": 55, "label": "25 Apr", "name": "Closing party", "detail": "with families"}], "today": {"day": 22, "label": "Today"}}}"#
        }
        ("timeline", true) => {
            r#"{"kind": "timeline", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "span_days": 58, "ticks": [{"day": 0, "label": "مارس"}, {"day": 31, "label": "أبريل"}], "events": [{"day": 2, "label": "3 مارس", "name": "الملصق", "detail": "طُبع", "done": true}, {"day": 8, "label": "9 مارس", "name": "التسجيل", "detail": "يبدأ", "done": true}, {"day": 28, "label": "29 مارس", "name": "لقاء مع مؤلف", "detail": "القاعة الرئيسة"}, {"day": 35, "label": "5 أبريل", "name": "تبادل الكتب", "detail": "كل الفروع"}, {"day": 55, "label": "25 أبريل", "name": "حفل الختام", "detail": "مع العائلات"}], "today": {"day": 22, "label": "اليوم"}}}"#
        }
        ("process_cards", false) => {
            r#"{"kind": "process_cards", "data": {"caveat": "Sample figures, for illustration only.", "cards": [{"value": "3480", "title": "Visits", "text": "this month", "tone": "blue"}, {"value": "214", "title": "New members", "text": "joined at the desk", "tone": "teal"}, {"value": "37", "title": "Events booked", "text": "by members", "tone": "good"}]}}"#
        }
        ("process_cards", true) => {
            r#"{"kind": "process_cards", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "cards": [{"value": "3480", "title": "الزيارات", "text": "هذا الشهر", "tone": "blue"}, {"value": "214", "title": "أعضاء جدد", "text": "انضموا عند المكتب", "tone": "teal"}, {"value": "37", "title": "فعاليات محجوزة", "text": "من الأعضاء", "tone": "good"}]}}"#
        }
        ("value_target", false) => {
            r#"{"kind": "value_target", "data": {"caveat": "Sample figures, for illustration only.", "target": 250, "unit": "K", "segments": [{"value": 117, "label": "Donated", "tone": "blue"}, {"value": 33, "label": "Promised, not yet paid", "tone": "good"}, {"value": 51, "label": "In final talks", "tone": "muted"}], "cards": [{"value": "29K", "name": "Town fund", "text": "Decision on 3 April", "tone": "ink"}, {"value": "9K", "name": "Local shop", "text": "Offer made in March", "tone": "ink"}, {"value": "6K", "name": "School fair", "text": "Date to be set", "tone": "ink"}, {"value": "7K", "name": "Book sale", "text": "Planned for May", "tone": "ink"}], "conclusion": "Even if all four arrive, 49K is still missing: more fundraising is needed."}}"#
        }
        ("value_target", true) => {
            r#"{"kind": "value_target", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "target": 250, "unit": "ألف", "segments": [{"value": 117, "label": "تبرعات وصلت", "tone": "blue"}, {"value": 33, "label": "وعود لم تُدفع بعد", "tone": "good"}, {"value": 51, "label": "قيد التفاوض", "tone": "muted"}], "cards": [{"value": "29 ألفًا", "name": "صندوق البلدة", "text": "القرار في 3 أبريل", "tone": "ink"}, {"value": "9 آلاف", "name": "متجر محلي", "text": "قُدّم العرض في مارس", "tone": "ink"}, {"value": "6 آلاف", "name": "سوق المدرسة", "text": "الموعد لم يُحدَّد", "tone": "ink"}, {"value": "7 آلاف", "name": "بيع الكتب", "text": "مخطط في مايو", "tone": "ink"}], "conclusion": "حتى لو وصلت الأربعة جميعها يبقى 49 ألفًا ناقصًا: نحتاج إلى جمع تبرعات إضافي."}}"#
        }
        ("tracker", false) => {
            r#"{"kind": "tracker", "data": {"caveat": "Sample figures, for illustration only.", "stages": ["Ordered", "Received", "Catalogued", "On shelf"], "rows": [{"label": "Title A", "states": ["done", "done", "done", "done"], "note": "On the shelf"}, {"label": "Title B", "states": ["done", "done", "block", "todo"], "note": "Waiting for the catalogue record"}, {"label": "Title C", "states": ["done", "done", "todo", "todo"], "note": "In the cataloguing queue"}, {"label": "Title D", "states": ["done", "block", "todo", "todo"], "note": "Delivery delayed"}]}}"#
        }
        ("tracker", true) => {
            r#"{"kind": "tracker", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "stages": ["طُلب", "وصل", "فُهرس", "على الرف"], "rows": [{"label": "العنوان أ", "states": ["done", "done", "done", "done"], "note": "على الرف"}, {"label": "العنوان ب", "states": ["done", "done", "block", "todo"], "note": "بانتظار سجلّ الفهرسة"}, {"label": "العنوان ج", "states": ["done", "done", "todo", "todo"], "note": "في قائمة الفهرسة"}, {"label": "العنوان د", "states": ["done", "block", "todo", "todo"], "note": "تأخّر التوصيل"}]}}"#
        }
        ("chain", false) => {
            r#"{"kind": "chain", "data": {"caveat": "Sample figures, for illustration only.", "title": "OPENING A NEW BRANCH", "items": [{"state": "done", "text": "Site chosen"}, {"state": "done", "text": "Plan approved"}, {"state": "block", "text": "Fire check still open"}, {"state": "todo", "text": "Shelving ordered"}, {"state": "todo", "text": "Staff hired"}, {"state": "todo", "text": "Doors open"}]}}"#
        }
        ("chain", true) => {
            r#"{"kind": "chain", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "title": "افتتاح فرع جديد", "items": [{"state": "done", "text": "اختيار الموقع"}, {"state": "done", "text": "اعتماد المخطط"}, {"state": "block", "text": "فحص السلامة ما زال مفتوحًا"}, {"state": "todo", "text": "طلب الأرفف"}, {"state": "todo", "text": "توظيف العاملين"}, {"state": "todo", "text": "فتح الأبواب"}]}}"#
        }
        ("bullet_bars", false) => {
            r#"{"kind": "bullet_bars", "data": {"caveat": "Sample figures, for illustration only.", "lo": 50, "rows": [{"label": "Central", "actual": 87.4, "plan": 89, "right": "Plan 89%, -1.6"}, {"label": "Riverside", "actual": 91, "plan": 89, "right": "Plan 89%, +2"}, {"label": "Hillview", "actual": 68, "plan": 77, "right": "Plan 77%, -9"}, {"label": "Eastgate", "actual": 89, "plan": 88, "right": "Plan 88%, +1"}, {"label": "Oakfield", "actual": 74, "plan": 79, "right": "Plan 79%, -5"}]}}"#
        }
        ("bullet_bars", true) => {
            r#"{"kind": "bullet_bars", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "lo": 50, "rows": [{"label": "المركزي", "actual": 87.4, "plan": 89, "right": "الخطة 89%، -1.6"}, {"label": "الضفة", "actual": 91, "plan": 89, "right": "الخطة 89%، +2"}, {"label": "التلة", "actual": 68, "plan": 77, "right": "الخطة 77%، -9"}, {"label": "الشرقي", "actual": 89, "plan": 88, "right": "الخطة 88%، +1"}, {"label": "البستان", "actual": 74, "plan": 79, "right": "الخطة 79%، -5"}]}}"#
        }
        ("dot_row", false) => {
            r#"{"kind": "dot_row", "data": {"caveat": "Sample figures, for illustration only.", "groups": [{"count": 8, "tone": "good", "label": "Checked"}, {"count": 5, "tone": "warn", "label": "Being checked"}, {"count": 3, "tone": "bad", "label": "Closed for repair"}]}}"#
        }
        ("dot_row", true) => {
            r#"{"kind": "dot_row", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "groups": [{"count": 8, "tone": "good", "label": "فُحص"}, {"count": 5, "tone": "warn", "label": "قيد الفحص"}, {"count": 3, "tone": "bad", "label": "مغلق للصيانة"}]}}"#
        }
        ("person_row", false) => {
            r#"{"kind": "person_row", "data": {"caveat": "Sample figures, for illustration only.", "count": 7, "missing": 2, "labels": ["Head", "Lending", "Reference", "Digital", "Events", "Archive", "Outreach"]}}"#
        }
        ("person_row", true) => {
            r#"{"kind": "person_row", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "count": 7, "missing": 2, "labels": ["الإدارة", "الإعارة", "المراجع", "الرقمي", "الفعاليات", "الأرشيف", "التواصل"]}}"#
        }
        ("variance_bars", false) => {
            r#"{"kind": "variance_bars", "data": {"caveat": "Sample figures, for illustration only.", "rows": [{"label": "Central", "plan": 520, "actual": 563, "pct": 8.3, "tone": ""}, {"label": "Riverside", "plan": 360, "actual": 367, "pct": 1.9, "tone": ""}, {"label": "Hillview", "plan": 285, "actual": 277, "pct": -2.8, "tone": ""}, {"label": "Eastgate", "plan": 150, "actual": 166, "pct": 10.7, "tone": ""}, {"label": "Oakfield", "plan": 220, "actual": 220, "pct": 0, "tone": ""}]}}"#
        }
        ("variance_bars", true) => {
            r#"{"kind": "variance_bars", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "rows": [{"label": "المركزي", "plan": 520, "actual": 563, "pct": 8.3, "tone": ""}, {"label": "الضفة", "plan": 360, "actual": 367, "pct": 1.9, "tone": ""}, {"label": "التلة", "plan": 285, "actual": 277, "pct": -2.8, "tone": ""}, {"label": "الشرقي", "plan": 150, "actual": 166, "pct": 10.7, "tone": ""}, {"label": "البستان", "plan": 220, "actual": 220, "pct": 0, "tone": ""}]}}"#
        }
        ("gantt_range", false) => {
            r#"{"kind": "gantt_range", "data": {"caveat": "Sample figures, for illustration only.", "start": "2027-03-01", "end": "2027-05-24", "today": "2027-04-05", "tick_days": 14, "soon_days": 7, "rows": [{"label": "Shelf survey", "from": "2027-03-08", "to": "2027-03-29", "done": true}, {"label": "Catalogue check", "from": "2027-03-15", "to": "2027-04-02"}, {"label": "Repaint reading rooms", "from": "2027-04-01", "to": "2027-04-09"}, {"label": "Furniture delivery", "from": "2027-04-12", "to": "2027-04-30"}, {"label": "Supplier visit", "from": null, "to": "2027-04-16", "external": true}, {"label": "Staff training", "from": "2027-04-19", "to": null}, {"label": "Fire inspection", "from": "2027-05-03", "to": "2027-05-17", "external": true}]}}"#
        }
        ("gantt_range", true) => {
            r#"{"kind": "gantt_range", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "start": "2027-03-01", "end": "2027-05-24", "today": "2027-04-05", "tick_days": 14, "soon_days": 7, "rows": [{"label": "مسح الرفوف", "from": "2027-03-08", "to": "2027-03-29", "done": true}, {"label": "مراجعة الفهرس", "from": "2027-03-15", "to": "2027-04-02"}, {"label": "طلاء قاعات القراءة", "from": "2027-04-01", "to": "2027-04-09"}, {"label": "توريد الأثاث", "from": "2027-04-12", "to": "2027-04-30"}, {"label": "زيارة المورّد", "from": null, "to": "2027-04-16", "external": true}, {"label": "تدريب الموظفين", "from": "2027-04-19", "to": null}, {"label": "فحص السلامة", "from": "2027-05-03", "to": "2027-05-17", "external": true}]}}"#
        }
        ("waterfall", false) => {
            r#"{"kind": "waterfall", "data": {"caveat": "Sample figures, for illustration only.", "unit": "", "target": 4000, "from_zero": true, "steps": [{"label": "January stock", "kind": "total", "value": 3120}, {"label": "New books", "kind": "delta", "value": 540}, {"label": "Withdrawn", "kind": "delta", "value": -210}, {"label": "Donated", "kind": "delta", "value": 180}, {"label": "Now", "kind": "subtotal"}]}}"#
        }
        ("waterfall", true) => {
            r#"{"kind": "waterfall", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "unit": "", "target": 4000, "from_zero": true, "steps": [{"label": "مخزون يناير", "kind": "total", "value": 3120}, {"label": "كتب جديدة", "kind": "delta", "value": 540}, {"label": "مسحوبة", "kind": "delta", "value": -210}, {"label": "مُهداة", "kind": "delta", "value": 180}, {"label": "الآن", "kind": "subtotal"}]}}"#
        }
        ("range_dots", false) => {
            r#"{"kind": "range_dots", "data": {"caveat": "Sample figures, for illustration only.", "scale": "linear", "min": 0, "max": 9, "ticks": 3, "title": "Books per member (dots) and active members, % (columns)", "legend": ["Last year", "This year"], "show_median": true, "col_heads": ["Before", "Now"], "highlight": "Fell since last year", "rows": [{"label": "Central", "values": [3.8, 6.4], "end_label": "+2.6", "cols": ["51", "69"]}, {"label": "Riverside", "values": [5.1, 4.7], "end_label": "-0.4", "cols": ["73", "68"], "tone": "bad"}, {"label": "Hillview", "values": [1.9, 7.8], "end_label": "+5.9", "cols": ["29", "33"]}, {"label": "Eastgate", "values": [4.4, 5.7], "end_label": "+1.3", "cols": ["46", "59"]}, {"label": "Oakfield", "values": [6.1, 8.4], "end_label": "+2.3", "cols": ["88", "91"]}]}}"#
        }
        ("range_dots", true) => {
            r#"{"kind": "range_dots", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "scale": "linear", "min": 0, "max": 9, "ticks": 3, "title": "كتب لكل عضو (النقاط) ونسبة الأعضاء النشطين % (العمودان)", "legend": ["العام الماضي", "هذا العام"], "show_median": true, "col_heads": ["سابقًا", "الآن"], "highlight": "تراجع عن العام الماضي", "rows": [{"label": "المركزي", "values": [3.8, 6.4], "end_label": "+2.6", "cols": ["51", "69"]}, {"label": "الضفة", "values": [5.1, 4.7], "end_label": "-0.4", "cols": ["73", "68"], "tone": "bad"}, {"label": "التلة", "values": [1.9, 7.8], "end_label": "+5.9", "cols": ["29", "33"]}, {"label": "الشرقي", "values": [4.4, 5.7], "end_label": "+1.3", "cols": ["46", "59"]}, {"label": "البستان", "values": [6.1, 8.4], "end_label": "+2.3", "cols": ["88", "91"]}]}}"#
        }
        ("clustered_columns", false) => {
            r#"{"kind": "clustered_columns", "data": {"caveat": "Sample figures, for illustration only.", "title": "Library visits per month, in hundreds", "unit": "", "legend": ["Last year", "This year"], "cats": [{"label": "Jan", "a": 118, "b": 124}, {"label": "Feb", "a": 109, "b": 115}, {"label": "Mar", "a": 131, "b": 138}, {"label": "Apr", "a": 126, "b": 134}, {"label": "May", "a": 141, "b": 150}, {"label": "Jun", "a": 152, "b": 166}, {"label": "Jul", "a": 163, "b": 171}, {"label": "Aug", "a": 149, "b": 158}, {"label": "Sep", "a": 137, "b": 144}, {"label": "Oct", "a": 128, "b": 136}, {"label": "Nov", "a": 121, "b": 129}, {"label": "Dec", "a": 133, "b": 146}]}}"#
        }
        ("clustered_columns", true) => {
            r#"{"kind": "clustered_columns", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "title": "زيارات المكتبة في الشهر، بالمئات", "unit": "", "legend": ["العام الماضي", "هذا العام"], "cats": [{"label": "يناير", "a": 118, "b": 124}, {"label": "فبراير", "a": 109, "b": 115}, {"label": "مارس", "a": 131, "b": 138}, {"label": "أبريل", "a": 126, "b": 134}, {"label": "مايو", "a": 141, "b": 150}, {"label": "يونيو", "a": 152, "b": 166}, {"label": "يوليو", "a": 163, "b": 171}, {"label": "أغسطس", "a": 149, "b": 158}, {"label": "سبتمبر", "a": 137, "b": 144}, {"label": "أكتوبر", "a": 128, "b": 136}, {"label": "نوفمبر", "a": 121, "b": 129}, {"label": "ديسمبر", "a": 133, "b": 146}]}}"#
        }
        ("kv_cards", false) => {
            r#"{"kind": "kv_cards", "data": {"caveat": "Sample figures, for illustration only.", "cols": 3, "cards": [{"title": "Lending", "rows": [{"value": "1486", "text": "Items on loan"}, {"value": "213", "text": "Returned today"}, {"value": "69", "text": "Overdue"}]}, {"title": "Members", "rows": [{"value": "2210", "text": "Active"}, {"value": "214", "text": "New this month"}, {"value": "87", "text": "Lapsed"}]}, {"title": "Events", "rows": [{"value": "36", "text": "Booked"}, {"value": "29", "text": "Attended"}, {"value": "7", "text": "On the waiting list"}]}]}}"#
        }
        ("kv_cards", true) => {
            r#"{"kind": "kv_cards", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "cols": 3, "cards": [{"title": "الإعارة", "rows": [{"value": "1486", "text": "مواد معارة"}, {"value": "213", "text": "أُعيدت اليوم"}, {"value": "69", "text": "متأخرة"}]}, {"title": "الأعضاء", "rows": [{"value": "2210", "text": "نشطون"}, {"value": "214", "text": "جدد هذا الشهر"}, {"value": "87", "text": "منقطعون"}]}, {"title": "الفعاليات", "rows": [{"value": "36", "text": "محجوزة"}, {"value": "29", "text": "حضرها الأعضاء"}, {"value": "7", "text": "في قائمة الانتظار"}]}]}}"#
        }
        ("flow_rows", false) => {
            r#"{"kind": "flow_rows", "data": {"caveat": "Sample figures, for illustration only.", "heads": ["Topic", "Fact", "Result"], "rows": [{"label": "Late returns", "tag": "RISK", "tone": "bad", "fact": "69 items are more than a week late", "result": "Send a reminder this Friday"}, {"label": "Study desks", "tag": "WATCH", "tone": "warn", "fact": "Desks are full after 3 pm", "result": "Open the side room on weekdays"}, {"label": "Children's corner", "tag": "ON TRACK", "tone": "good", "fact": "Story hour is booked out", "result": "Keep the current plan"}, {"label": "Old catalogue", "tag": "NEW", "tone": "blue", "fact": "A scanner arrived this week", "result": "Name a volunteer to scan it"}]}}"#
        }
        ("flow_rows", true) => {
            r#"{"kind": "flow_rows", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "heads": ["الموضوع", "الواقع", "النتيجة"], "rows": [{"label": "الإعارات المتأخرة", "tag": "خطر", "tone": "bad", "fact": "69 مادة تأخرت أكثر من أسبوع", "result": "إرسال تذكير يوم الجمعة"}, {"label": "مقاعد الدراسة", "tag": "مراقبة", "tone": "warn", "fact": "المقاعد ممتلئة بعد الثالثة عصرًا", "result": "فتح القاعة الجانبية في أيام الأسبوع"}, {"label": "ركن الأطفال", "tag": "على المسار", "tone": "good", "fact": "ساعة القصة محجوزة بالكامل", "result": "الإبقاء على الخطة الحالية"}, {"label": "الفهرس القديم", "tag": "جديد", "tone": "blue", "fact": "وصل الماسح الضوئي هذا الأسبوع", "result": "تسمية متطوّع لمسحه"}]}}"#
        }
        ("statement_panel", false) => {
            r#"{"kind": "statement_panel", "data": {"caveat": "Sample figures, for illustration only.", "kicker": "KEY POINT", "statement": "Quiet hours are the library's best-kept resource.", "support": "A supporting line gives the reason, or the figure behind it.", "footer": "Visitor survey, spring term", "dark": true}}"#
        }
        ("statement_panel", true) => {
            r#"{"kind": "statement_panel", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "kicker": "الفكرة الرئيسة", "statement": "ساعات الهدوء أثمن ما تملكه المكتبة.", "support": "سطر داعم يذكر السبب أو الرقم الذي يقف خلف الفكرة.", "footer": "استبيان الزوار، فصل الربيع", "dark": true}}"#
        }
        ("wbs_tree", false) => {
            r#"{"kind": "wbs_tree", "data": {"caveat": "Sample figures, for illustration only.", "root": "Spring reading programme", "columns": 1, "branches": [{"name": "Venue", "status": "On track", "tone": "good", "items": [{"value": "good", "text": "Hall booked"}, {"value": "good", "text": "Chairs delivered"}, {"value": "warn", "text": "Sound check"}]}, {"name": "Content", "status": "At risk", "tone": "warn", "items": [{"value": "warn", "text": "Book list"}, {"value": "bad", "text": "Guest authors"}, {"value": "good", "text": "Posters"}, {"value": "good", "text": "Leaflets"}]}, {"name": "People", "status": "Blocked", "tone": "bad", "items": [{"value": "bad", "text": "Volunteers"}, {"value": "warn", "text": "Training"}]}, {"name": "Budget", "status": "Planned", "tone": "muted", "items": [{"value": "", "text": "First quote"}, {"value": "", "text": "Second quote"}, {"value": "", "text": "Final sign-off"}]}]}}"#
        }
        ("wbs_tree", true) => {
            r#"{"kind": "wbs_tree", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "root": "برنامج القراءة الربيعي", "columns": 1, "branches": [{"name": "المكان", "status": "على المسار", "tone": "good", "items": [{"value": "good", "text": "حجز القاعة"}, {"value": "good", "text": "وصول المقاعد"}, {"value": "warn", "text": "اختبار الصوت"}]}, {"name": "المحتوى", "status": "معرّض للخطر", "tone": "warn", "items": [{"value": "warn", "text": "قائمة الكتب"}, {"value": "bad", "text": "المؤلفون الضيوف"}, {"value": "good", "text": "الملصقات"}, {"value": "good", "text": "النشرات"}]}, {"name": "الأشخاص", "status": "متعثر", "tone": "bad", "items": [{"value": "bad", "text": "المتطوعون"}, {"value": "warn", "text": "التدريب"}]}, {"name": "الميزانية", "status": "مخطط", "tone": "muted", "items": [{"value": "", "text": "العرض الأول"}, {"value": "", "text": "العرض الثاني"}, {"value": "", "text": "الاعتماد النهائي"}]}]}}"#
        }
        ("hub_spoke", false) => {
            r#"{"kind": "hub_spoke", "data": {"caveat": "Sample figures, for illustration only.", "centre": "Reading programme", "nodes": [{"title": "Children", "text": "Story hour and picture-book mornings", "tone": ""}, {"title": "Teens", "text": "Film club and writing group", "tone": ""}, {"title": "Adults", "text": "Reading clubs and author talks", "tone": ""}, {"title": "Seniors", "text": "Large-print corner and tea afternoons", "tone": ""}, {"title": "Schools", "text": "Class visits and book boxes", "tone": ""}]}}"#
        }
        ("hub_spoke", true) => {
            r#"{"kind": "hub_spoke", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "centre": "برنامج القراءة", "nodes": [{"title": "الأطفال", "text": "ساعة القصة وصباحات الكتب المصوّرة", "tone": ""}, {"title": "المراهقون", "text": "نادي الأفلام ومجموعة الكتابة", "tone": ""}, {"title": "البالغون", "text": "أندية القراءة ولقاءات المؤلفين", "tone": ""}, {"title": "كبار السن", "text": "ركن الخط الكبير وعصريات الشاي", "tone": ""}, {"title": "المدارس", "text": "زيارات الصفوف وصناديق الكتب", "tone": ""}]}}"#
        }
        ("dot_matrix", false) => {
            r#"{"kind": "dot_matrix", "data": {"caveat": "Sample figures, for illustration only.", "columns": ["Safety check", "Stock count", "Staff briefed", "Doors open"], "rows": [{"label": "Central", "flags": [true, true, true, true], "text": "Open since March", "tone": ""}, {"label": "Riverside", "flags": [true, true, true, false], "text": "Opening next week", "tone": ""}, {"label": "Hillview", "flags": [true, true, false, false], "text": "Staff briefing on Monday", "tone": ""}, {"label": "Eastgate", "flags": [true, false, false, false], "text": "Stock count booked", "tone": ""}, {"label": "Oakfield", "flags": [false, false, false, false], "text": "Waiting for the safety check", "tone": ""}], "legend": ["Done", "Not yet"]}}"#
        }
        ("dot_matrix", true) => {
            r#"{"kind": "dot_matrix", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "columns": ["فحص السلامة", "جرد المخزون", "إحاطة الموظفين", "فتح الأبواب"], "rows": [{"label": "المركزي", "flags": [true, true, true, true], "text": "مفتوح منذ مارس", "tone": ""}, {"label": "الضفة", "flags": [true, true, true, false], "text": "يفتح الأسبوع القادم", "tone": ""}, {"label": "التلة", "flags": [true, true, false, false], "text": "إحاطة الموظفين يوم الاثنين", "tone": ""}, {"label": "الشرقي", "flags": [true, false, false, false], "text": "موعد الجرد محجوز", "tone": ""}, {"label": "البستان", "flags": [false, false, false, false], "text": "بانتظار فحص السلامة", "tone": ""}], "legend": ["تم", "لم يتم بعد"]}}"#
        }
        ("roadmap", false) => {
            r#"{"kind": "roadmap", "data": {"caveat": "Sample figures, for illustration only.", "columns": [{"head": "This week", "tone": "blue", "cards": ["Name a lead for each task", "Check the shelf labels"]}, {"head": "This month", "tone": "good", "cards": ["Try the Sunday opening", "Train the front desk"]}, {"head": "This term", "tone": "teal", "cards": ["Add eight study desks"]}, {"head": "Later", "tone": "sky", "cards": ["Open the new branch"]}]}}"#
        }
        ("roadmap", true) => {
            r#"{"kind": "roadmap", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "columns": [{"head": "هذا الأسبوع", "tone": "blue", "cards": ["تسمية مسؤول لكل مهمة", "مراجعة ملصقات الرفوف"]}, {"head": "هذا الشهر", "tone": "good", "cards": ["تجربة الفتح أيام الأحد", "تدريب مكتب الاستقبال"]}, {"head": "هذا الفصل", "tone": "teal", "cards": ["إضافة ثمانية مقاعد دراسة"]}, {"head": "لاحقًا", "tone": "sky", "cards": ["افتتاح الفرع الجديد"]}]}}"#
        }
        ("heat_table", false) => {
            r#"{"kind": "heat_table", "data": {"caveat": "Sample figures, for illustration only.", "columns": ["Children", "Teens", "Adults"], "counts": [53, 67, 89], "hi": 65, "lo": 33, "rows": [{"label": "Quiet study space", "values": [85, 52, null]}, {"label": "Opening hours", "values": [68, 73, 49]}, {"label": "Book choice", "values": [45, 28, 58]}, {"label": "Computers", "values": [28, 9, 6]}, {"label": "Events", "values": [91, 69, 53]}, {"label": "Café", "values": [40, null, 8]}]}}"#
        }
        ("heat_table", true) => {
            r#"{"kind": "heat_table", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "columns": ["الأطفال", "المراهقون", "البالغون"], "counts": [53, 67, 89], "hi": 65, "lo": 33, "rows": [{"label": "مكان دراسة هادئ", "values": [85, 52, null]}, {"label": "ساعات الدوام", "values": [68, 73, 49]}, {"label": "اختيار الكتب", "values": [45, 28, 58]}, {"label": "الحواسيب", "values": [28, 9, 6]}, {"label": "الفعاليات", "values": [91, 69, 53]}, {"label": "المقهى", "values": [40, null, 8]}]}}"#
        }
        ("tier_cards", false) => {
            r#"{"kind": "tier_cards", "data": {"caveat": "Sample figures, for illustration only.", "lead": "Share of members who borrowed from each shelf this year (%)", "tiers": [{"name": "Core shelves", "tone": "good", "items": [{"value": "77", "text": "Fiction"}, {"value": "69", "text": "Children's books"}, {"value": "58", "text": "Crime"}]}, {"name": "Seasonal", "tone": "blue", "items": [{"value": "49", "text": "Cookery"}, {"value": "36", "text": "Travel"}]}, {"name": "Rarely borrowed", "tone": "muted", "items": []}]}}"#
        }
        ("tier_cards", true) => {
            r#"{"kind": "tier_cards", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "lead": "نسبة الأعضاء الذين استعاروا من كل رفّ هذا العام (%)", "tiers": [{"name": "الرفوف الأساسية", "tone": "good", "items": [{"value": "77", "text": "الروايات"}, {"value": "69", "text": "كتب الأطفال"}, {"value": "58", "text": "القصص البوليسية"}]}, {"name": "موسمية", "tone": "blue", "items": [{"value": "49", "text": "الطبخ"}, {"value": "36", "text": "السفر"}]}, {"name": "نادرة الإعارة", "tone": "muted", "items": []}]}}"#
        }
        ("priority_matrix", false) => {
            r#"{"kind": "priority_matrix", "data": {"caveat": "Sample figures, for illustration only.", "x_label": "Cost to fix", "y_label": "Benefit to visitors", "quadrants": ["Quick wins", "Plan", "Low priority", "Skip"], "points": [{"n": 1, "label": "Wider returns slot", "x": 9, "y": 83, "tone": ""}, {"n": 2, "label": "New study desks", "x": 68, "y": 79, "tone": ""}, {"n": 3, "label": "Brighter signs", "x": 14, "y": 38, "tone": ""}, {"n": 4, "label": "Café corner", "x": 79, "y": 29, "tone": ""}, {"n": 5, "label": "Longer opening hours", "x": 63, "y": 65, "tone": ""}, {"n": 6, "label": "Faster internet", "x": 37, "y": 74, "tone": ""}, {"n": 7, "label": "Repaint the lobby", "x": 52, "y": 8, "tone": ""}, {"n": 8, "label": "Large-print shelf", "x": 33, "y": 58, "tone": ""}]}}"#
        }
        ("priority_matrix", true) => {
            r#"{"kind": "priority_matrix", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "x_label": "تكلفة المعالجة", "y_label": "الفائدة للزوار", "quadrants": ["مكاسب سريعة", "تخطيط", "أولوية منخفضة", "تجاهل"], "points": [{"n": 1, "label": "فتحة إعادة أوسع", "x": 9, "y": 83, "tone": ""}, {"n": 2, "label": "مقاعد دراسة جديدة", "x": 68, "y": 79, "tone": ""}, {"n": 3, "label": "لافتات أوضح", "x": 14, "y": 38, "tone": ""}, {"n": 4, "label": "ركن المقهى", "x": 79, "y": 29, "tone": ""}, {"n": 5, "label": "ساعات دوام أطول", "x": 63, "y": 65, "tone": ""}, {"n": 6, "label": "إنترنت أسرع", "x": 37, "y": 74, "tone": ""}, {"n": 7, "label": "إعادة طلاء البهو", "x": 52, "y": 8, "tone": ""}, {"n": 8, "label": "رف الخط الكبير", "x": 33, "y": 58, "tone": ""}]}}"#
        }
        ("table", false) => {
            r#"{"kind": "table", "data": {"caveat": "Sample figures, for illustration only.", "header": ["Item", "What we saw", "What to do"], "widths": [29, 36, 37], "status": true, "bold_first": true, "rows": [{"cells": ["Returns slot", "Jams on busy days", "Fit a wider slot"], "tone": "bad"}, {"cells": ["Door sensor", "Counts visitors twice", "Re-calibrate it in April"], "tone": "warn"}, {"cells": ["Story corner", "Nothing to report", "Keep the current routine"], "tone": "good"}, {"cells": ["Atlas shelf", "No owner named", "Pick someone to look after it"], "tone": "warn"}]}}"#
        }
        ("table", true) => {
            r#"{"kind": "table", "data": {"caveat": "أرقام تجريبية للتوضيح فقط.", "header": ["البند", "ما لاحظناه", "ما ينبغي فعله"], "widths": [29, 36, 37], "status": true, "bold_first": true, "rows": [{"cells": ["فتحة الإعادة", "تنحشر في أيام الازدحام", "تركيب فتحة أوسع"], "tone": "bad"}, {"cells": ["حسّاس الباب", "يعدّ الزائر مرتين", "إعادة ضبطه في أبريل"], "tone": "warn"}, {"cells": ["ركن القصص", "لا شيء يستدعي الذكر", "الإبقاء على الروتين الحالي"], "tone": "good"}, {"cells": ["رفّ الأطالس", "لم يُسمَّ مسؤول", "اختيار من يتولّى أمره"], "tone": "warn"}]}}"#
        }
        _ => "{}",
    }
}
