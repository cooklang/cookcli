# Pantry
pantry-title = مخزون المخزن
pantry-intro = ما هو موجود في المنزل، حسب مكان حفظه. تستبعد قائمة التسوق ما لديك بالفعل.
pantry-unreadable = تعذّرت قراءة ملف المخزن
pantry-empty = مخزنك فارغ
pantry-filters = عرض
pantry-filter-all = الكل
pantry-filter-low = على وشك النفاد
pantry-filter-out = نفد من المخزون
pantry-filter-expiring = تنتهي صلاحيته قريبًا
pantry-filter-empty = لا يوجد عنصر يطابق هذا الفلتر.
pantry-stock-ok = متوفر
pantry-expired = منتهي الصلاحية
pantry-expires-today = تنتهي صلاحيته اليوم
pantry-expires-in =
    { $count ->
        [zero] خلال { $count } يوم
        [one] خلال يوم واحد
        [two] خلال يومين
        [few] خلال { $count } أيام
        [many] خلال { $count } يومًا
       *[other] خلال { $count } يوم
    }
pantry-section = { $name }
pantry-no-config = لم يُعثر على إعدادات للمخزن
pantry-create-config = أنشئ ملف pantry.conf لتتبّع مخزونك
pantry-configure = إعداد المخزن ←
pantry-manage = إدارة المخزن

# Pantry Item Fields
pantry-item-name = اسم العنصر
pantry-item-quantity = الكمية
pantry-item-bought = تاريخ الشراء:
pantry-item-bought-date = تاريخ الشراء
pantry-item-expire = تنتهي صلاحيته:
pantry-item-expire-date = تاريخ انتهاء الصلاحية
pantry-item-low = ينخفض عند:
pantry-item-low-threshold = حد انخفاض المخزون
pantry-placeholder-quantity = مثال: 500%g أو 2%L
pantry-placeholder-low = مثال: 100%g أو 2

# Pantry Actions
pantry-add-item = إضافة عنصر
pantry-add = إضافة
pantry-edit-item = تعديل العنصر
pantry-remove-item = إزالة العنصر
pantry-remove-confirm = هل تريد إزالة { $name } من { $section }؟
pantry-confirm-remove-template = هل تريد إزالة %s من %s؟
pantry-mark-low = تعليم كمنخفض
pantry-restock = إعادة التزويد
pantry-save = حفظ
pantry-cancel = إلغاء
pantry-section-label = القسم
pantry-section-required = أعطِ القسم اسمًا
pantry-general-quantity-only = العناصر الموجودة قبل القسم الأول لا يمكن أن تحمل إلا كمية. انقل العنصر إلى قسم لتضيف له تواريخ أو حدًا للانخفاض.
pantry-section-freezer = المجمّد
pantry-section-fridge = الثلاجة
pantry-section-pantry = المخزن
pantry-section-spices = البهارات
pantry-section-general = عام
pantry-tab-items = العناصر
pantry-tab-text = النص
pantry-text-intro = عدّل الملف مباشرة: سطر [section]، ثم عنصر واحد في كل سطر، يُكتب name = "quantity" أو name = {"{"} quantity = "…", bought = "…", expire = "…", low = "…" {"}"}. الأسطر التي تبدأ بـ # تعليقات.
pantry-text-save = حفظ الملف
pantry-text-saved = تم الحفظ
pantry-text-conflict = تم تغيير ملف المخزن في مكان آخر أثناء تعديلك. نصّك محفوظ؛ احفظ مرة أخرى ليحل محل ذلك التغيير.
pantry-rename-section = إعادة تسمية القسم
pantry-section-name = اسم القسم
pantry-failed-rename = فشلت إعادة تسمية القسم
pantry-failed-save-file = تعذّر حفظ الملف
pantry-optional = (اختياري)
pantry-failed-add = فشلت إضافة العنصر
pantry-item-name-required = أعطِ العنصر اسمًا
pantry-item-exists = %s موجود بالفعل في %s
pantry-section-name-taken = يوجد بالفعل قسم أو عنصر باسم %s
pantry-failed-update = فشل تحديث العنصر
pantry-failed-remove = فشلت إزالة العنصر
