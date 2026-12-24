# Recipe Listing
recipes-title = كل الوصفات
recipes-directory-title = { $name }
recipes-empty = لم يُعثر على وصفات في هذا المجلد.
recipes-count =
    { $count ->
        [zero] لا وصفات
        [one] وصفة واحدة
        [two] وصفتان
        [few] { $count } وصفات
        [many] { $count } وصفة
       *[other] { $count } وصفة
    }

# Recipe Display
recipe-ingredients = المكوّنات
recipe-steps = طريقة التحضير
recipe-notes = ملاحظات
recipe-cookware = أدوات الطبخ
recipe-optional = (اختياري)
recipe-note-optional = ({ $note }، اختياري)
recipe-timers = المؤقّتات
recipe-tags = الوسوم
recipe-add-to-shopping = إضافة إلى قائمة التسوق
recipe-add-all-to-shopping = إضافة الكل إلى قائمة التسوق
recipe-scale-label = المقدار
recipe-servings-label = حصص
recipe-written-for =
    { $count ->
        [zero] مكتوبة لـ { $count } حصة
        [one] مكتوبة لحصة واحدة
        [two] مكتوبة لحصتين
        [few] مكتوبة لـ { $count } حصص
        [many] مكتوبة لـ { $count } حصة
       *[other] مكتوبة لـ { $count } حصة
    }
recipe-written-for-hint = الكميات محسوبة من الوصفة الأصلية. قد تحتاج أوقات الطبخ وأحجام الأواني والتتبيل إلى تعديل. اضغط للعودة إلى عدد الحصص الأصلي.
recipe-scaled-from-original = ×{ $factor } من الوصفة الأصلية
recipe-scaled-from-original-hint = الكميات محسوبة من الوصفة الأصلية. قد تحتاج أوقات الطبخ وأحجام الأواني والتتبيل إلى تعديل. اضغط للعودة إلى الوصفة الأصلية.
recipe-print = طباعة الوصفة
recipe-added = تمت الإضافة!
recipe-main-section = الرئيسي
recipe-preparation = التحضير

# Recipe Metadata
meta-course = الطبق
meta-cuisine = المطبخ
meta-diet = النظام الغذائي
meta-author = المؤلف
meta-source = المصدر
meta-prep-time = وقت التحضير
meta-cook-time = وقت الطبخ
meta-total-time = الوقت الإجمالي
meta-servings = الحصص
meta-difficulty = الصعوبة
meta-description = الوصف

# Recipe Types
recipe-type-menu = قائمة طعام
recipe-type-plan = خطة وجبات
plan-outside = خارج هذه الخطة
plan-nothing-planned = لا شيء مخطط
plan-add-to = إضافة إلى { $meal }، { $day }
plan-line-actions = تغيير
plan-move-to = نقل إلى…
plan-copy-to = نسخ إلى…
plan-remove = إزالة
plan-move-title = نقل إلى يوم آخر
plan-copy-title = نسخ إلى يوم آخر
plan-move = نقل
plan-copy = نسخ
plan-target-day = اليوم
plan-target-meal = الوجبة
plan-changed = تغيّرت الخطة منذ تحميل هذه الصفحة. أعِد التحميل لرؤيتها، ثم حاول مرة أخرى.
plan-save-failed = تعذّر حفظ الخطة.
plan-saved = تم حفظ الخطة
plan-reload = إعادة التحميل
plan-pick-label = الأيام المضافة إلى قائمة التسوق
plan-pick-all = الكل
plan-pick-week = الأيام السبعة القادمة
plan-pick-none = لا شيء
plan-add-days = إضافة الأيام إلى قائمة التسوق

# Today's Menu Banner
todays-menu-title = قائمة طعام اليوم
todays-menu-from = من
todays-menu-view = عرض قائمة الطعام

# Sort Controls
sort-by = الترتيب حسب:
sort-name = الاسم
sort-modified = تاريخ التعديل
sort-created = تاريخ الإنشاء
sort-direction-toggle = عكس اتجاه الترتيب
random-recipe = وصفة عشوائية

# Cooking mode note card
recipe-cooking-note = ملاحظة

# Tag pages
tags-title = الوسوم
tags-empty = لا توجد وسوم بعد. أضف سطر tags إلى ترويسة الوصفة، مثل tags: dinner, pasta، لتظهر هنا.
tag-empty = لا توجد وصفة تحمل هذا الوسم.
tags-count =
    { $count ->
        [zero] لا وسوم
        [one] وسم واحد
        [two] وسمان
        [few] { $count } وسوم
        [many] { $count } وسمًا
       *[other] { $count } وسم
    }
tags-popular = الأكثر شيوعًا
tags-all = كل الوسوم
tags-order = الترتيب
tags-order-name = أ–ي
tags-order-count = الأكثر استخدامًا
tags-filter = تصفية الوسوم
tags-filter-empty = لا يوجد وسم يطابق هذا الفلتر.
tag-refine = تضييق النتائج
tag-refine-all = عرض كل الوسوم

# Not translated yet: these messages are in English until a speaker of the language writes them.
meta-created-by = Created by
meta-created-at = Created on
meta-modified-by = Modified by
meta-modified-at = Modified on
meta-file-title = File
meta-translated-from = Translated from

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = المكوّنات
cli-recipe-cookware = أدوات الطبخ
cli-recipe-steps = الخطوات
cli-recipe-instructions = طريقة التحضير
cli-recipe-description = الوصف
cli-recipe-section = القسم { $number }
cli-recipe-optional = اختياري
cli-recipe-note = ملاحظة
cli-recipe-recipe = وصفة
cli-recipe-author = المؤلف
cli-recipe-source = المصدر
cli-recipe-time = الوقت
cli-recipe-prep-time = وقت التحضير
cli-recipe-cook-time = وقت الطهي
cli-recipe-total-time = الوقت الإجمالي
cli-recipe-servings = الحصص

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Back to the recipe
