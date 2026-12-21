# Pantry
pantry-title = 库存清单
pantry-intro = 家里有什么，按存放位置归类。购物清单会略去你已经有的东西。
pantry-unreadable = 无法读取库存文件
pantry-empty = 你的库存是空的
pantry-filters = 显示
pantry-filter-all = 全部
pantry-filter-low = 余量不足
pantry-filter-out = 已用完
pantry-filter-expiring = 即将到期
pantry-filter-empty = 没有符合此筛选条件的物品。
pantry-stock-ok = 有库存
pantry-expired = 已过期
pantry-expires-today = 今天到期
pantry-expires-in =
    { $count ->
       *[other] { $count } 天后到期
    }
pantry-section = { $name }
pantry-no-config = 未找到库存配置
pantry-create-config = 创建 pantry.conf 文件以记录你的库存
pantry-configure = 配置库存 →
pantry-manage = 管理库存

# Pantry Item Fields
pantry-item-name = 物品名称
pantry-item-quantity = 数量
pantry-item-bought = 购买时间：
pantry-item-bought-date = 购买日期
pantry-item-expire = 到期时间：
pantry-item-expire-date = 到期日期
pantry-item-low = 余量不足阈值：
pantry-item-low-threshold = 余量不足阈值
pantry-placeholder-quantity = 例如：500%g 或 2%L
pantry-placeholder-low = 例如：100%g 或 2

# Pantry Actions
pantry-add-item = 添加物品
pantry-add = 添加
pantry-edit-item = 编辑物品
pantry-remove-item = 移除物品
pantry-remove-confirm = 从 { $section } 中移除 { $name }？
pantry-confirm-remove-template = 从 %s 中移除 %s？
pantry-mark-low = 标记为余量不足
pantry-restock = 补货
pantry-save = 保存
pantry-cancel = 取消
pantry-section-label = 分区
pantry-section-required = 请给分区起个名字
pantry-general-quantity-only = 第一个分区之前的物品只能有数量。把它移入某个分区，才能设置日期或余量标记。
pantry-section-freezer = 冷冻室
pantry-section-fridge = 冷藏室
pantry-section-pantry = 食品柜
pantry-section-spices = 香料
pantry-section-general = 通用
pantry-tab-items = 物品
pantry-tab-text = 文本
pantry-text-intro = 直接编辑文件：先写一行 [分区]，然后每行一件物品，写作 名称 = "数量" 或 名称 = {"{"} quantity = "…", bought = "…", expire = "…", low = "…" {"}"}。以 # 开头的行是注释。
pantry-text-save = 保存文件
pantry-text-saved = 已保存
pantry-text-conflict = 你编辑期间库存文件已在别处修改。你的文本已保留；再次保存即可用它替换那处更改。
pantry-rename-section = 重命名分区
pantry-section-name = 分区名称
pantry-failed-rename = 无法重命名分区
pantry-failed-save-file = 无法保存文件
pantry-optional = （可选）
pantry-failed-add = 无法添加物品
pantry-item-name-required = 请给物品起个名字
pantry-item-exists = %s 已经在 %s 中了
pantry-section-name-taken = 已经有一个名为 %s 的分区或物品
pantry-failed-update = 无法更新物品
pantry-failed-remove = 无法移除物品
