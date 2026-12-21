# Shopping List
shopping-title = قائمة التسوق
shopping-empty = قائمة التسوق فارغة
shopping-no-items = لا توجد عناصر في قائمة التسوق. أضف وصفات للبدء.
shopping-no-recipes = لم تُحدَّد أي وصفات. أضف وصفات من صفحة الوصفة.
shopping-item-count =
    { $count ->
        [zero] لا عناصر
        [one] عنصر واحد
        [two] عنصران
        [few] { $count } عناصر
        [many] { $count } عنصرًا
       *[other] { $count } عنصر
    }
shopping-from-recipe = من { $recipeName }
shopping-clear-confirm = هل أنت متأكد من مسح كل العناصر؟
shopping-added = تمت إضافة { $itemName } إلى قائمة التسوق
shopping-removed = تمت إزالة { $itemName } من قائمة التسوق
shopping-cleared = تم مسح قائمة التسوق
shopping-export = تصدير
shopping-import = استيراد
shopping-mark-done = تعليم كمكتمل
shopping-mark-undone = تعليم كغير مكتمل
shopping-selected-recipes = الوصفات المحددة
shopping-clear-all = مسح الكل
shopping-in-pantry = في مخزنك
shopping-pantry-unused = تعذّرت قراءة ملف المخزن، لذلك لم يُستبعد من هذه القائمة أي شيء موجود في مخزنك.
shopping-pantry-open = افتح المخزن لإصلاحه
shopping-remove = إزالة
shopping-extra-items = عناصر أخرى
shopping-add-placeholder = أضف عنصرًا، مثال: حليب 2 l
shopping-add-label = أضف عنصرًا إلى قائمة التسوق
shopping-paste-title = العناصر الملصقة
shopping-paste-add = إضافة العناصر
shopping-paste-remove = استبعاد هذا السطر
shopping-paste-restore = إعادة هذا السطر
shopping-item-changed = تغيّر هذا العنصر في مكان آخر، لذا أُعيد تحميل القائمة. حاول التعديل مرة أخرى.
shopping-add-recipes-first = يُرجى إضافة بعض الوصفات أولًا
shopping-failed-to-generate = فشل إنشاء قائمة التسوق
shopping-warnings = بعض الوصفات تحتاج إلى مراجعة، لذا قد ينقص القائمة شيء:
shopping-warning-not-a-number = { $recipe }: تعذّر تحجيم الوصفة { $reference } إلى { $amount }، لأنها ليست رقمًا. أُضيفت إلى القائمة كما هي مكتوبة، لا كمكوّناتها.
shopping-warning-no-servings = { $recipe }: تعذّر تحجيم الوصفة { $reference } إلى { $amount }: ليس لها عدد صحيح من الحصص، مثل `servings: 4`. أُضيفت إلى القائمة كما هي مكتوبة، لا كمكوّناتها.
shopping-warning-no-yield = { $recipe }: تعذّر تحجيم الوصفة { $reference } إلى { $amount }: لا تذكر الكمية التي تنتجها. أضف حقل yield بالصيغة number%unit، مثل `yield: 500%{ $unit }`. أُضيفت إلى القائمة كما هي مكتوبة، لا كمكوّناتها.
shopping-warning-yield-unit = { $recipe }: تعذّر تحجيم الوصفة { $reference } إلى { $amount }: كمية إنتاجها بوحدة { $unit }، فاطلبها بوحدة { $unit }. أُضيفت إلى القائمة كما هي مكتوبة، لا كمكوّناتها.
shopping-warning-non-positive-base = { $recipe }: تعذّر تحجيم الوصفة { $reference } إلى { $amount }: فهي تعلن `{ $declared }`، فلا يوجد ما يُحجَّم منه. أُضيفت إلى القائمة كما هي مكتوبة، لا كمكوّناتها.
shopping-failed-to-add = فشلت الإضافة إلى قائمة التسوق
shopping-error = خطأ
shopping-print = طباعة
shopping-include-in-list = تضمين في قائمة التسوق
shopping-optional = (اختياري)
shopping-copy = نسخ
shopping-copied = تم النسخ!
shopping-copy-failed = فشل النسخ
shopping-copy-options = خيارات النسخ
shopping-copy-include-aisles = تضمين أسماء الأقسام
shopping-copy-include-amounts = تضمين الكميات
