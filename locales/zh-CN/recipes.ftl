# Recipe Listing
recipes-title = 全部食谱
recipes-directory-title = { $name }
recipes-empty = 此目录中没有食谱。
recipes-count =
    { $count ->
       *[other] { $count } 个食谱
    }

# Recipe Display
recipe-ingredients = 食材
recipe-steps = 做法
recipe-notes = 备注
recipe-cookware = 厨具
recipe-optional = （可选）
recipe-note-optional = （{ $note }，可选）
recipe-timers = 计时器
recipe-tags = 标签
recipe-add-to-shopping = 加入购物清单
recipe-add-all-to-shopping = 全部加入购物清单
recipe-scale-label = 倍数
recipe-servings-label = 份
recipe-written-for =
    { $count ->
       *[other] 原为 { $count } 份
    }
recipe-written-for-hint = 用量按原食谱换算。烹饪时间、锅具大小和调味可能需要调整。选中可返回原始份数。
recipe-scaled-from-original = ×原食谱的 { $factor }
recipe-scaled-from-original-hint = 用量按原食谱换算。烹饪时间、锅具大小和调味可能需要调整。选中可返回原食谱。
recipe-print = 打印食谱
recipe-added = 已添加！
recipe-main-section = 主料
recipe-preparation = 准备

# Recipe Metadata
meta-course = 类别
meta-cuisine = 菜系
meta-diet = 饮食
meta-author = 作者
meta-source = 来源
meta-prep-time = 准备时间
meta-cook-time = 烹饪时间
meta-total-time = 总时间
meta-servings = 份数
meta-difficulty = 难度
meta-description = 描述

# Recipe Types
recipe-type-menu = 菜单
recipe-type-plan = 餐食计划
plan-outside = 本计划之外
plan-nothing-planned = 暂无安排
plan-add-to = 添加到 { $day } 的 { $meal }
plan-line-actions = 更改
plan-move-to = 移动到…
plan-copy-to = 复制到…
plan-remove = 移除
plan-move-title = 移动到另一天
plan-copy-title = 复制到另一天
plan-move = 移动
plan-copy = 复制
plan-target-day = 日期
plan-target-meal = 餐次
plan-changed = 此页面加载后计划已更改。请重新加载查看，然后再试一次。
plan-save-failed = 无法保存计划。
plan-saved = 计划已保存
plan-reload = 重新加载
plan-pick-label = 加入购物清单的日期
plan-pick-all = 全部
plan-pick-week = 接下来 7 天
plan-pick-none = 无
plan-add-days = 将选中的日期加入购物清单

# Today's Menu Banner
todays-menu-title = 今日菜单
todays-menu-from = 来自
todays-menu-view = 查看菜单

# Sort Controls
sort-by = 排序方式：
sort-name = 名称
sort-modified = 修改时间
sort-created = 创建时间
sort-direction-toggle = 切换排序方向
random-recipe = 随机食谱

# Cooking mode note card
recipe-cooking-note = 备注

# Tag pages
tags-title = 标签
tags-empty = 还没有标签。在食谱的前言里添加一行 tags，如 tags: 晚餐, 意面，即可在此列出。
tag-empty = 没有食谱带有这个标签。
tags-count =
    { $count ->
       *[other] { $count } 个标签
    }
tags-popular = 常用
tags-all = 全部标签
tags-order = 排序
tags-order-name = 名称顺序
tags-order-count = 最常用
tags-filter = 筛选标签
tags-filter-empty = 没有符合此筛选条件的标签。
tag-refine = 缩小范围
tag-refine-all = 显示全部标签

# Not translated yet: these messages are in English until a speaker of the language writes them.
meta-created-by = Created by
meta-created-at = Created on
meta-modified-by = Modified by
meta-modified-at = Modified on
meta-file-title = File
meta-translated-from = Translated from

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = 食材
cli-recipe-cookware = 厨具
cli-recipe-steps = 步骤
cli-recipe-instructions = 做法
cli-recipe-description = 描述
cli-recipe-section = 第 { $number } 部分
cli-recipe-optional = 可选
cli-recipe-note = 备注
cli-recipe-recipe = 食谱
cli-recipe-author = 作者
cli-recipe-source = 来源
cli-recipe-time = 时间
cli-recipe-prep-time = 准备时间
cli-recipe-cook-time = 烹饪时间
cli-recipe-total-time = 总时间
cli-recipe-servings = 份数

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Back to the recipe
