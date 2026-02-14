# 生成文档
根据spec\0000-mora-feature.md列出的功能需求，生成一个PRD文档，放置在spec\0001-mora-prd.md，如需画图，用mermaid chart实现

# 生成spec文档
根据spec\0001-mora-prd.md文档生成具体的spec文档，放置在spec\0001-mora-spec.md下，如需画图，用mermaid chart实现

# 生成implementation plan
根据spec\0001-mora-spec.md生成具体的implementation plan，放置在spec\0002-mora-implementation-plan.md下

# 开始执行
开始按照拆分的阶段执行把，每阶段的总结放在.\report目录下,前端的UI风格参考example\ui.html

# 需求调整
做出这样的调整，增加一个项目模块。
每个项目要要映射到本地的一个具体的根目录，所有的子目录及媒体文件都要同步到本地，应用内展示的也是本地的图片。

## 问题
为什么我在电脑本身的文件夹系统里给我的项目目录放进了一张图片，在应用中又看不到呢？

## 问题2
刷新了也没有，我需要自动检测文件变化，轻量就行，其实你直接就展示本地的文件不可以吗？别做太重了，过滤一下只展示媒体文
  件就行啊。
## 问题3
我都没有配置对象存储的信息，为什么还一直显示同步成功，如果没配置的话，就不要自动同步，手动同步点击也要提醒先配置信息