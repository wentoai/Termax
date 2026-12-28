//! 运行时国际化（zh-CN / en-US）
//!
//! 支持运行时切换语言；这里用静态查表保持零依赖。

#[allow(clippy::if_same_then_else)]
pub fn t(locale: &str, key: &str) -> &'static str {
    let en = locale == "en-US";
    match key {
        // ── 通用 ──
        "app.name" => {
            if en {
                "Termax"
            } else {
                "Termax"
            }
        }
        "common.ok" => {
            if en {
                "OK"
            } else {
                "确定"
            }
        }
        "common.cancel" => {
            if en {
                "Cancel"
            } else {
                "取消"
            }
        }
        "common.close" => {
            if en {
                "Close"
            } else {
                "关闭"
            }
        }
        "common.save" => {
            if en {
                "Save"
            } else {
                "保存"
            }
        }
        "common.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "common.edit" => {
            if en {
                "Edit"
            } else {
                "编辑"
            }
        }
        "common.add" => {
            if en {
                "Add"
            } else {
                "添加"
            }
        }
        "common.yes" => {
            if en {
                "Yes"
            } else {
                "是"
            }
        }
        "common.no" => {
            if en {
                "No"
            } else {
                "否"
            }
        }
        "common.refresh" => {
            if en {
                "Refresh"
            } else {
                "刷新"
            }
        }
        "common.copy" => {
            if en {
                "Copy"
            } else {
                "复制"
            }
        }
        "common.paste" => {
            if en {
                "Paste"
            } else {
                "粘贴"
            }
        }
        "common.connect" => {
            if en {
                "Connect"
            } else {
                "连接"
            }
        }
        "common.retry" => {
            if en {
                "Retry"
            } else {
                "重试"
            }
        }
        "common.back" => {
            if en {
                "Back"
            } else {
                "返回"
            }
        }
        "common.confirm" => {
            if en {
                "Confirm"
            } else {
                "确认"
            }
        }
        "common.default" => {
            if en {
                "Default"
            } else {
                "默认"
            }
        }

        // ── 标题栏 / 顶栏 ──
        "titleBar.settings" => {
            if en {
                "Settings"
            } else {
                "设置"
            }
        }
        "titleBar.minimize" => {
            if en {
                "Minimize"
            } else {
                "最小化"
            }
        }
        "titleBar.maximize" => {
            if en {
                "Maximize"
            } else {
                "最大化"
            }
        }
        "titleBar.restore" => {
            if en {
                "Restore"
            } else {
                "还原"
            }
        }
        "titleBar.close" => {
            if en {
                "Close"
            } else {
                "关闭窗口"
            }
        }
        "titleBar.toggleSidebar" => {
            if en {
                "Toggle sidebar"
            } else {
                "切换侧栏"
            }
        }
        "titleBar.newConnection" => {
            if en {
                "New Connection"
            } else {
                "新建连接"
            }
        }
        "titleBar.sftpBrowser" => {
            if en {
                "SFTP Browser"
            } else {
                "传输"
            }
        }
        "titleBar.splitTerminal" => {
            if en {
                "Split terminal"
            } else {
                "分屏终端"
            }
        }
        "titleBar.closeSplit" => {
            if en {
                "Close split"
            } else {
                "关闭分屏"
            }
        }
        "titleBar.splitRight" => {
            if en {
                "Split Right"
            } else {
                "左右分屏"
            }
        }
        "titleBar.splitDown" => {
            if en {
                "Split Down"
            } else {
                "上下分屏"
            }
        }
        "titleBar.toggleTheme" => {
            if en {
                "Toggle theme"
            } else {
                "切换主题"
            }
        }
        "splash.title" => {
            if en {
                "SSH Terminal"
            } else {
                "SSH 终端"
            }
        }
        "quick.search" => {
            if en {
                "Search connections..."
            } else {
                "搜索连接…"
            }
        }
        "quick.newSSH" => {
            if en {
                "New SSH Connection"
            } else {
                "新建 SSH 连接"
            }
        }
        "quick.newSSHDesc" => {
            if en {
                "Connect to a remote server via SSH"
            } else {
                "通过 SSH 连接到远程服务器"
            }
        }
        "quick.local" => {
            if en {
                "Local Terminal"
            } else {
                "本地终端"
            }
        }
        "quick.localDesc" => {
            if en {
                "Open a shell on this machine"
            } else {
                "打开本机 Shell 终端"
            }
        }
        "quick.wsl" => {
            if en {
                "WSL"
            } else {
                "WSL"
            }
        }
        "quick.wslDesc" => {
            if en {
                "Windows Subsystem for Linux"
            } else {
                "Windows Subsystem for Linux"
            }
        }
        "quick.saved" => {
            if en {
                "Saved"
            } else {
                "已保存"
            }
        }
        "quick.recent" => {
            if en {
                "Recent"
            } else {
                "最近"
            }
        }
        "quick.noResults" => {
            if en {
                "No results"
            } else {
                "无匹配结果"
            }
        }
        "statusBar.connections" => {
            if en {
                "{count} connection(s)"
            } else {
                "{count} 个连接"
            }
        }
        "statusBar.noConnections" => {
            if en {
                "No connections"
            } else {
                "无连接"
            }
        }
        "statusBar.broadcasting" => {
            if en {
                "Broadcasting ({count})"
            } else {
                "广播中 ({count})"
            }
        }

        // ── 侧栏 ──
        "sidebar.connections" => {
            if en {
                "Connections"
            } else {
                "连接"
            }
        }
        "sidebar.connect" => {
            if en {
                "Connect"
            } else {
                "连接"
            }
        }
        "sidebar.edit" => {
            if en {
                "Edit"
            } else {
                "编辑"
            }
        }
        "sidebar.browseFiles" => {
            if en {
                "Browse Files"
            } else {
                "浏览文件"
            }
        }
        "sidebar.duplicate" => {
            if en {
                "Duplicate Config"
            } else {
                "复制配置"
            }
        }
        "sidebar.duplicateSuffix" => {
            if en {
                "(Copy)"
            } else {
                "(副本)"
            }
        }
        "sidebar.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "forward.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "forward.edit" => {
            if en {
                "Edit"
            } else {
                "编辑"
            }
        }
        "monitoring.title" => {
            if en {
                "System Monitor"
            } else {
                "系统监控"
            }
        }
        "sidebar.title" => {
            if en {
                "Connections"
            } else {
                "连接列表"
            }
        }
        "sidebar.empty" => {
            if en {
                "No saved connections"
            } else {
                "还没有保存的连接"
            }
        }
        "sidebar.expandAll" => {
            if en {
                "Expand All"
            } else {
                "展开全部"
            }
        }
        "sidebar.collapseAll" => {
            if en {
                "Collapse All"
            } else {
                "折叠全部"
            }
        }
        "sidebar.copyGroup" => {
            if en {
                "Copy group"
            } else {
                "复制分组名"
            }
        }
        "sidebar.localShell" => {
            if en {
                "Local Shells"
            } else {
                "本地 Shell"
            }
        }
        "sidebar.wsl" => {
            if en {
                "WSL Distros"
            } else {
                "WSL 发行版"
            }
        }
        "sidebar.credentials" => {
            if en {
                "Credentials"
            } else {
                "凭证管理"
            }
        }
        "sidebar.forwards" => {
            if en {
                "Port Forwarding"
            } else {
                "端口转发"
            }
        }
        "sidebar.newConnection" => {
            if en {
                "New SSH"
            } else {
                "新建 SSH"
            }
        }
        "sidebar.localTerminal" => {
            if en {
                "Local Terminal"
            } else {
                "本地终端"
            }
        }

        // ── 主区域 / 标签页 ──
        "tabs.empty" => {
            if en {
                "No open terminals"
            } else {
                "没有打开的终端"
            }
        }
        "tabs.confirmClose" => {
            if en {
                "Close this tab?"
            } else {
                "确定关闭这个标签页？"
            }
        }
        "tabs.confirmCloseOthers" => {
            if en {
                "Close all other tabs?"
            } else {
                "确定关闭其他所有标签页？"
            }
        }
        "tabs.confirmCloseRight" => {
            if en {
                "Close all tabs to the right?"
            } else {
                "确定关闭右侧所有标签页？"
            }
        }
        "titleBar.closeTab" => {
            if en {
                "Close Tab"
            } else {
                "关闭标签"
            }
        }
        "titleBar.closeOthers" => {
            if en {
                "Close Others"
            } else {
                "关闭其他"
            }
        }
        "titleBar.closeRight" => {
            if en {
                "Close to the Right"
            } else {
                "关闭右侧"
            }
        }
        "titleBar.reconnect" => {
            if en {
                "Reconnect"
            } else {
                "重连"
            }
        }
        "split.horizontal" => {
            if en {
                "Split Right"
            } else {
                "左右分屏"
            }
        }
        "split.vertical" => {
            if en {
                "Split Down"
            } else {
                "上下分屏"
            }
        }
        "split.close" => {
            if en {
                "Close Split"
            } else {
                "关闭分屏"
            }
        }
        "broadcast.title" => {
            if en {
                "Broadcast Input"
            } else {
                "广播输入"
            }
        }
        "broadcast.confirm" => {
            if en {
                "Start Broadcast"
            } else {
                "开始广播"
            }
        }
        "broadcast.selected" => {
            if en {
                "selected"
            } else {
                "已选"
            }
        }
        "broadcast.active" => {
            if en {
                "Broadcast On"
            } else {
                "广播中"
            }
        }
        "terminal.copy" => {
            if en {
                "Copy"
            } else {
                "复制"
            }
        }
        "terminal.paste" => {
            if en {
                "Paste"
            } else {
                "粘贴"
            }
        }
        "terminal.selectAll" => {
            if en {
                "Select All"
            } else {
                "全选"
            }
        }
        "terminal.clear" => {
            if en {
                "Clear"
            } else {
                "清屏"
            }
        }
        "terminal.pin" => {
            if en {
                "Pin"
            } else {
                "固定"
            }
        }
        "terminal.unpin" => {
            if en {
                "Unpin"
            } else {
                "取消固定"
            }
        }
        "terminal.search" => {
            if en {
                "Search"
            } else {
                "搜索"
            }
        }
        "terminal.searchPlaceholder" => {
            if en {
                "Search terminal..."
            } else {
                "搜索终端内容..."
            }
        }
        "terminal.notFound" => {
            if en {
                "No matches"
            } else {
                "未找到匹配项"
            }
        }
        "welcome.subtitle" => {
            if en {
                "Native SSH / local terminal built on Rune"
            } else {
                "基于 Rune 原生渲染的 SSH / 本地终端"
            }
        }
        "welcome.hint" => {
            if en {
                "Pick a saved connection on the left, or start from Local Terminal / New SSH above"
            } else {
                "点击左侧已保存的连接，或使用顶部「本地终端」/「新建 SSH」开始"
            }
        }
        "mobile.sessions" => {
            if en {
                "Sessions"
            } else {
                "会话"
            }
        }
        "mobile.terminal" => {
            if en {
                "Terminal"
            } else {
                "终端"
            }
        }

        // ── 状态栏 ──
        "status.ready" => {
            if en {
                "Ready"
            } else {
                "就绪"
            }
        }
        "status.noSession" => {
            if en {
                "No active session"
            } else {
                "无活动会话"
            }
        }
        "status.connected" => {
            if en {
                "Connected"
            } else {
                "已连接"
            }
        }
        "status.connecting" => {
            if en {
                "Connecting"
            } else {
                "连接中"
            }
        }
        "status.copiedSelection" => {
            if en {
                "Selection copied"
            } else {
                "已复制选区"
            }
        }
        "status.noSelection" => {
            if en {
                "No text selected"
            } else {
                "没有选中的文本"
            }
        }
        "status.pasted" => {
            if en {
                "Pasted"
            } else {
                "已粘贴"
            }
        }
        "status.imePreedit" => {
            if en {
                "Composing"
            } else {
                "输入中"
            }
        }
        "status.localTerminal" => {
            if en {
                "Local terminal"
            } else {
                "本地终端"
            }
        }
        "status.localFailed" => {
            if en {
                "Failed to start local terminal"
            } else {
                "本地终端启动失败"
            }
        }
        "status.connectingTo" => {
            if en {
                "Connecting to"
            } else {
                "正在连接"
            }
        }
        "status.connectFailed" => {
            if en {
                "Connection failed"
            } else {
                "连接失败"
            }
        }
        "status.scriptDemo" => {
            if en {
                "Demo terminal (static sample)"
            } else {
                "演示终端（静态样例）"
            }
        }
        "status.settingsSaved" => {
            if en {
                "Settings saved"
            } else {
                "设置已保存"
            }
        }

        // ── 连接表单 ──
        "form.newSshTitle" => {
            if en {
                "New SSH Connection"
            } else {
                "新建 SSH 连接"
            }
        }
        "form.nameOptional" => {
            if en {
                "Name (optional)"
            } else {
                "名称（可选）"
            }
        }
        "form.host" => {
            if en {
                "Host"
            } else {
                "主机"
            }
        }
        "form.port" => {
            if en {
                "Port"
            } else {
                "端口"
            }
        }
        "form.username" => {
            if en {
                "Username"
            } else {
                "用户名"
            }
        }
        "form.password" => {
            if en {
                "Password"
            } else {
                "密码"
            }
        }
        "form.errHost" => {
            if en {
                "Please enter a host"
            } else {
                "请填写主机地址"
            }
        }
        "form.errUser" => {
            if en {
                "Please enter a username"
            } else {
                "请填写用户名"
            }
        }
        "form.saveFailed" => {
            if en {
                "Failed to save"
            } else {
                "保存失败"
            }
        }
        "form.bastion" => {
            if en {
                "Jump Hosts"
            } else {
                "跳板机"
            }
        }
        "form.proxy" => {
            if en {
                "Proxy"
            } else {
                "代理"
            }
        }
        "form.authMethod" => {
            if en {
                "Authentication"
            } else {
                "认证方式"
            }
        }
        "form.authPassword" => {
            if en {
                "Password"
            } else {
                "密码"
            }
        }
        "form.authKey" => {
            if en {
                "Private Key"
            } else {
                "密钥"
            }
        }
        "form.authCredential" => {
            if en {
                "Saved Credential"
            } else {
                "已保存凭证"
            }
        }
        "form.keyPath" => {
            if en {
                "Key file path"
            } else {
                "密钥文件路径"
            }
        }
        "form.passphrase" => {
            if en {
                "Passphrase (optional)"
            } else {
                "密钥密码（可选）"
            }
        }
        "form.pickFile" => {
            if en {
                "Browse..."
            } else {
                "浏览..."
            }
        }
        "form.addBastion" => {
            if en {
                "Add Jump Host"
            } else {
                "添加跳板机"
            }
        }
        "form.addProxy" => {
            if en {
                "Add Proxy"
            } else {
                "添加代理"
            }
        }
        "form.noProxy" => {
            if en {
                "No proxy"
            } else {
                "未配置代理"
            }
        }
        "form.proxyType" => {
            if en {
                "Proxy type"
            } else {
                "代理类型"
            }
        }
        "form.proxyHttp" => {
            if en {
                "HTTP"
            } else {
                "HTTP"
            }
        }
        "form.proxySocks5" => {
            if en {
                "SOCKS5"
            } else {
                "SOCKS5"
            }
        }
        "form.bastionItem" => {
            if en {
                "Jump host"
            } else {
                "跳板机"
            }
        }

        // ── 设置 ──
        "settings.title" => {
            if en {
                "Settings"
            } else {
                "设置"
            }
        }
        "settings.tabGeneral" => {
            if en {
                "General"
            } else {
                "通用"
            }
        }
        "settings.tabTerminal" => {
            if en {
                "Terminal"
            } else {
                "终端"
            }
        }
        "settings.tabAbout" => {
            if en {
                "About"
            } else {
                "关于"
            }
        }
        "settings.technology" => {
            if en {
                "Technology"
            } else {
                "技术栈"
            }
        }
        "settings.language" => {
            if en {
                "Language"
            } else {
                "语言"
            }
        }
        "settings.theme" => {
            if en {
                "Theme"
            } else {
                "主题"
            }
        }
        "settings.themeSystem" => {
            if en {
                "Follow System"
            } else {
                "跟随系统"
            }
        }
        "settings.themeDark" => {
            if en {
                "Dark"
            } else {
                "深色"
            }
        }
        "settings.themeLight" => {
            if en {
                "Light"
            } else {
                "浅色"
            }
        }
        "settings.darkTerminalTheme" => {
            if en {
                "Dark terminal theme"
            } else {
                "深色终端主题"
            }
        }
        "settings.lightTerminalTheme" => {
            if en {
                "Light terminal theme"
            } else {
                "浅色终端主题"
            }
        }
        "settings.rememberWindowSize" => {
            if en {
                "Remember window size"
            } else {
                "记住窗口大小"
            }
        }
        "settings.confirmTabClose" => {
            if en {
                "Confirm before closing tab"
            } else {
                "关闭标签页前确认"
            }
        }
        "settings.debugMode" => {
            if en {
                "Debug mode"
            } else {
                "调试模式"
            }
        }
        "settings.fallback" => {
            if en {
                "Fallback font"
            } else {
                "备用字体"
            }
        }
        "settings.fontFallbackNone" => {
            if en {
                "None"
            } else {
                "无"
            }
        }
        "settings.uiFont" => {
            if en {
                "UI Font"
            } else {
                "UI 字体"
            }
        }
        "settings.uiFontDefault" => {
            if en {
                "Inter (Default)"
            } else {
                "Inter（默认）"
            }
        }
        "settings.scrollbackLines" => {
            if en {
                "Scrollback Lines"
            } else {
                "回滚缓冲区行数"
            }
        }
        "settings.scrollbackPlaceholder" => {
            if en {
                "e.g. 10000 (500 - 50000)"
            } else {
                "例如：10000（500 - 50000）"
            }
        }
        "settings.scrollbarStyle" => {
            if en {
                "Scrollbar Style"
            } else {
                "滚动条样式"
            }
        }
        "settings.scrollbarVisible" => {
            if en {
                "Always Visible"
            } else {
                "始终可见"
            }
        }
        "settings.scrollbarHidden" => {
            if en {
                "Hidden"
            } else {
                "隐藏"
            }
        }
        "settings.scrollbarAuto" => {
            if en {
                "Auto Hide"
            } else {
                "自动隐藏"
            }
        }
        "settings.fontFamily" => {
            if en {
                "Terminal font"
            } else {
                "终端字体"
            }
        }
        "settings.fontSize" => {
            if en {
                "Font size"
            } else {
                "字体大小"
            }
        }
        "settings.cursorStyle" => {
            if en {
                "Cursor style"
            } else {
                "光标样式"
            }
        }
        "settings.cursorBlock" => {
            if en {
                "Block"
            } else {
                "方块"
            }
        }
        "settings.cursorUnderline" => {
            if en {
                "Underline"
            } else {
                "下划线"
            }
        }
        "settings.cursorBar" => {
            if en {
                "Bar"
            } else {
                "竖线"
            }
        }
        "settings.cursorBlink" => {
            if en {
                "Cursor blink"
            } else {
                "光标闪烁"
            }
        }
        "settings.copyOnSelect" => {
            if en {
                "Copy on select"
            } else {
                "选中即复制"
            }
        }
        "settings.rightClickAction" => {
            if en {
                "Right click action"
            } else {
                "右键行为"
            }
        }
        "settings.rightClickPaste" => {
            if en {
                "Paste"
            } else {
                "粘贴"
            }
        }
        "settings.rightClickCopyPaste" => {
            if en {
                "Copy / Paste"
            } else {
                "有选区复制，否则粘贴"
            }
        }
        "settings.rightClickNone" => {
            if en {
                "None"
            } else {
                "无操作"
            }
        }
        "settings.enableWebLinks" => {
            if en {
                "Enable web links"
            } else {
                "启用超链接点击"
            }
        }
        "settings.webLinksModifier" => {
            if en {
                "Link click modifier"
            } else {
                "打开链接修饰键"
            }
        }
        "settings.modifierNone" => {
            if en {
                "None"
            } else {
                "无"
            }
        }
        "settings.modifierCtrl" => {
            if en {
                "Ctrl"
            } else {
                "Ctrl"
            }
        }
        "settings.localShell" => {
            if en {
                "Local shell"
            } else {
                "本地 Shell"
            }
        }
        "settings.editorCommand" => {
            if en {
                "External editor"
            } else {
                "外部编辑器命令"
            }
        }
        "settings.editorCommandPlaceholder" => {
            if en {
                "e.g. code --wait"
            } else {
                "例如：code --wait"
            }
        }
        "settings.editorCommandHint" => {
            if en {
                "Command used for SFTP remote editing; empty uses the system default"
            } else {
                "SFTP 远程编辑调用的命令，留空使用系统默认程序"
            }
        }
        "settings.downloadPath" => {
            if en {
                "Download directory"
            } else {
                "下载目录"
            }
        }
        "settings.downloadPathPlaceholder" => {
            if en {
                "Empty uses the system Downloads folder"
            } else {
                "留空使用系统下载目录"
            }
        }
        "settings.downloadPathHint" => {
            if en {
                "Where SFTP downloads are saved"
            } else {
                "SFTP 下载文件的保存目录"
            }
        }
        "settings.customColors" => {
            if en {
                "Custom terminal colors"
            } else {
                "自定义终端配色"
            }
        }
        "settings.customColorsHint" => {
            if en {
                "Select the Custom terminal theme to apply. Hex values, empty falls back to theme defaults."
            } else {
                "在终端主题中选择「Custom」后生效；十六进制颜色，留空回退主题默认值"
            }
        }
        "settings.customAnsiHint" => {
            if en {
                "ANSI 16-color palette (leave empty to use theme defaults; comma separated hex)"
            } else {
                "ANSI 16 色调色板（留空使用主题默认，逗号分隔十六进制）"
            }
        }
        "settings.ansiBlack" => {
            if en {
                "Black"
            } else {
                "黑"
            }
        }
        "settings.ansiRed" => {
            if en {
                "Red"
            } else {
                "红"
            }
        }
        "settings.ansiGreen" => {
            if en {
                "Green"
            } else {
                "绿"
            }
        }
        "settings.ansiYellow" => {
            if en {
                "Yellow"
            } else {
                "黄"
            }
        }
        "settings.ansiBlue" => {
            if en {
                "Blue"
            } else {
                "蓝"
            }
        }
        "settings.ansiMagenta" => {
            if en {
                "Magenta"
            } else {
                "品红"
            }
        }
        "settings.ansiCyan" => {
            if en {
                "Cyan"
            } else {
                "青"
            }
        }
        "settings.ansiWhite" => {
            if en {
                "White"
            } else {
                "白"
            }
        }
        "settings.ansiBrightBlack" => {
            if en {
                "Bright Black"
            } else {
                "亮黑"
            }
        }
        "settings.ansiBrightRed" => {
            if en {
                "Bright Red"
            } else {
                "亮红"
            }
        }
        "settings.ansiBrightGreen" => {
            if en {
                "Bright Green"
            } else {
                "亮绿"
            }
        }
        "settings.ansiBrightYellow" => {
            if en {
                "Bright Yellow"
            } else {
                "亮黄"
            }
        }
        "settings.ansiBrightBlue" => {
            if en {
                "Bright Blue"
            } else {
                "亮蓝"
            }
        }
        "settings.ansiBrightMagenta" => {
            if en {
                "Bright Magenta"
            } else {
                "亮品红"
            }
        }
        "settings.ansiBrightCyan" => {
            if en {
                "Bright Cyan"
            } else {
                "亮青"
            }
        }
        "settings.ansiBrightWhite" => {
            if en {
                "Bright White"
            } else {
                "亮白"
            }
        }
        "settings.customBg" => {
            if en {
                "Background"
            } else {
                "背景色"
            }
        }
        "settings.customFg" => {
            if en {
                "Foreground"
            } else {
                "前景色"
            }
        }
        "settings.customAccent" => {
            if en {
                "Accent"
            } else {
                "强调色"
            }
        }
        "settings.customCursor" => {
            if en {
                "Cursor"
            } else {
                "光标色"
            }
        }
        "settings.autoCheckUpdate" => {
            if en {
                "Check for updates on startup"
            } else {
                "启动时自动检查更新"
            }
        }
        "update.title" => {
            if en {
                "Software Update"
            } else {
                "软件更新"
            }
        }
        "update.check" => {
            if en {
                "Check for Updates"
            } else {
                "检查更新"
            }
        }
        "update.restart" => {
            if en {
                "Restart to Update"
            } else {
                "重启并更新"
            }
        }
        "update.idle" => {
            if en {
                "Updates are verified with Ed25519 signatures (packaged releases)"
            } else {
                "更新包使用 Ed25519 签名校验（打包发布版启用）"
            }
        }
        "update.checking" => {
            if en {
                "Checking for updates..."
            } else {
                "正在检查更新…"
            }
        }
        "update.upToDate" => {
            if en {
                "You are up to date"
            } else {
                "当前已是最新版本"
            }
        }
        "update.available" => {
            if en {
                "New version v{version} is available"
            } else {
                "发现新版本 v{version}"
            }
        }
        "update.downloading" => {
            if en {
                "Downloading v{version}... {percent}% ({done} / {total})"
            } else {
                "正在下载 v{version}… {percent}% ({done} / {total})"
            }
        }
        "update.ready" => {
            if en {
                "v{version} is downloaded and verified; restart to apply"
            } else {
                "v{version} 已下载并通过签名校验，重启后生效"
            }
        }
        "update.installing" => {
            if en {
                "Installing v{version}..."
            } else {
                "正在安装 v{version}…"
            }
        }
        "update.disabled" => {
            if en {
                "In-app updates are disabled in this build (available in packaged releases)"
            } else {
                "当前构建不支持应用内更新（仅打包发布的安装版可用）"
            }
        }
        "update.notConfigured" => {
            if en {
                "Update signing public key is not configured (TERMAX_UPDATE_PUBLIC_KEY)"
            } else {
                "未配置更新签名公钥（TERMAX_UPDATE_PUBLIC_KEY）"
            }
        }
        "update.failed" => {
            if en {
                "Update failed: {error}"
            } else {
                "更新失败：{error}"
            }
        }
        "settings.aboutDesc" => {
            if en {
                "A modern SSH terminal client, rewritten with Rune."
            } else {
                "现代化的 SSH 终端客户端，使用 Rune 原生渲染重写"
            }
        }
        "settings.version" => {
            if en {
                "Version"
            } else {
                "版本"
            }
        }
        "settings.basedOn" => {
            if en {
                "UI framework"
            } else {
                "UI 框架"
            }
        }
        "settings.runeRev" => {
            if en {
                "Rune"
            } else {
                "Rune"
            }
        }
        "settings.fontDefault" => {
            if en {
                "Default monospace"
            } else {
                "默认等宽字体"
            }
        }

        // ── 通用选择器 ──
        "picker.title" => {
            if en {
                "Choose an option"
            } else {
                "请选择"
            }
        }

        // ── 连接管理 / 凭证 / 端口转发 / 监控 / SFTP（后续功能） ──
        "manager.title" => {
            if en {
                "Connection Manager"
            } else {
                "连接管理"
            }
        }
        "manager.password" => {
            if en {
                "Password"
            } else {
                "密码"
            }
        }
        "manager.authType" => {
            if en {
                "Auth"
            } else {
                "认证方式"
            }
        }
        "manager.namePlaceholder" => {
            if en {
                "Display name"
            } else {
                "显示名称"
            }
        }
        "manager.usernamePlaceholder" => {
            if en {
                "SSH username"
            } else {
                "SSH 用户名"
            }
        }
        "manager.username" => {
            if en {
                "Username"
            } else {
                "用户名"
            }
        }
        "manager.port" => {
            if en {
                "Port"
            } else {
                "端口"
            }
        }
        "manager.host" => {
            if en {
                "Host"
            } else {
                "主机"
            }
        }
        "manager.cancel" => {
            if en {
                "Cancel"
            } else {
                "取消"
            }
        }
        "manager.testSuccess" => {
            if en {
                "Connection successful"
            } else {
                "连接成功"
            }
        }
        "manager.editTitle" => {
            if en {
                "Edit Connection"
            } else {
                "编辑连接"
            }
        }
        "manager.sshTitle" => {
            if en {
                "SSH Connection"
            } else {
                "SSH 连接"
            }
        }
        "manager.saveChanges" => {
            if en {
                "Save Changes"
            } else {
                "保存更改"
            }
        }
        "manager.saveAndConnect" => {
            if en {
                "Save & Connect"
            } else {
                "保存并连接"
            }
        }
        "manager.saveBeforeTunnel" => {
            if en {
                "Save the connection first before configuring port forwarding"
            } else {
                "请先保存连接配置后再配置端口转发"
            }
        }
        "manager.settingTunnel" => {
            if en {
                "Tunnel"
            } else {
                "隧道"
            }
        }
        "manager.settingProxy" => {
            if en {
                "Proxy"
            } else {
                "代理"
            }
        }
        "manager.settingBastion" => {
            if en {
                "Jump Hosts"
            } else {
                "跳板机"
            }
        }
        "manager.settingGeneral" => {
            if en {
                "Basic"
            } else {
                "基本设置"
            }
        }
        "manager.new" => {
            if en {
                "New Connection"
            } else {
                "新建连接"
            }
        }
        "manager.edit" => {
            if en {
                "Edit Connection"
            } else {
                "编辑连接"
            }
        }
        "manager.test" => {
            if en {
                "Test Connection"
            } else {
                "测试连接"
            }
        }
        "manager.testing" => {
            if en {
                "Testing..."
            } else {
                "测试中..."
            }
        }
        "manager.testFail" => {
            if en {
                "Connection failed"
            } else {
                "连接失败"
            }
        }
        "manager.testConnFailed" => {
            if en {
                "Unable to connect to the server"
            } else {
                "无法连接到服务器"
            }
        }
        "manager.testAuthFailed" => {
            if en {
                "Authentication failed, check username and password"
            } else {
                "认证失败，请检查用户名和密码"
            }
        }
        "manager.testKeyRejected" => {
            if en {
                "Key was rejected, check private key configuration"
            } else {
                "密钥被拒绝，请检查私钥配置"
            }
        }
        "manager.testKeyError" => {
            if en {
                "Failed to load the private key, check the key path"
            } else {
                "密钥加载失败，请检查私钥文件路径"
            }
        }
        "manager.testTimeout" => {
            if en {
                "Connection timed out, check network and firewall settings"
            } else {
                "连接超时，请检查网络和防火墙设置"
            }
        }
        "manager.testOk" => {
            if en {
                "Connection successful"
            } else {
                "连接成功"
            }
        }
        "manager.empty" => {
            if en {
                "No connections yet"
            } else {
                "暂无连接配置"
            }
        }
        "manager.name" => {
            if en {
                "Name"
            } else {
                "名称"
            }
        }
        "manager.group" => {
            if en {
                "Group"
            } else {
                "分组"
            }
        }
        "manager.deleteConfirm" => {
            if en {
                "Delete this connection?"
            } else {
                "确定删除该连接配置？"
            }
        }
        "cred.filterAll" => {
            if en {
                "All"
            } else {
                "全部"
            }
        }
        "cred.filterKey" => {
            if en {
                "Keys"
            } else {
                "密钥"
            }
        }
        "cred.filterPassword" => {
            if en {
                "Passwords"
            } else {
                "密码"
            }
        }
        "cred.search" => {
            if en {
                "Search credentials..."
            } else {
                "搜索凭证…"
            }
        }
        "cred.backToList" => {
            if en {
                "Back to list"
            } else {
                "返回列表"
            }
        }
        "cred.add" => {
            if en {
                "Add Credential"
            } else {
                "添加凭证"
            }
        }
        "cred.close" => {
            if en {
                "Close"
            } else {
                "关闭"
            }
        }
        "cred.totalSuffix" => {
            if en {
                "credentials"
            } else {
                "个凭证"
            }
        }
        "cred.noMatch" => {
            if en {
                "No matching credentials"
            } else {
                "没有匹配的凭证"
            }
        }
        "cred.selectKeyFile" => {
            if en {
                "Select private key file"
            } else {
                "选择私钥文件"
            }
        }
        "cred.keyImported" => {
            if en {
                "Imported"
            } else {
                "已导入"
            }
        }
        "cred.reselect" => {
            if en {
                "Reselect"
            } else {
                "重新选择"
            }
        }
        "cred.passphraseOptional" => {
            if en {
                "Optional"
            } else {
                "可选"
            }
        }
        "cred.passwordPlaceholder" => {
            if en {
                "Enter password"
            } else {
                "输入密码"
            }
        }
        "cred.deleteUsedWarning" => {
            if en {
                "Used by {count} connection(s)"
            } else {
                "被 {count} 个连接引用"
            }
        }
        "cred.deleteHint" => {
            if en {
                "This action cannot be undone"
            } else {
                "此操作不可撤销"
            }
        }
        "cred.added" => {
            if en {
                "Credential added"
            } else {
                "凭证已添加"
            }
        }
        "cred.updated" => {
            if en {
                "Credential updated"
            } else {
                "凭证已更新"
            }
        }
        "cred.deleted" => {
            if en {
                "Credential deleted"
            } else {
                "凭证已删除"
            }
        }
        "cred.title" => {
            if en {
                "Credential Manager"
            } else {
                "凭证管理"
            }
        }
        "cred.new" => {
            if en {
                "New Credential"
            } else {
                "新建凭证"
            }
        }
        "cred.edit" => {
            if en {
                "Edit Credential"
            } else {
                "编辑凭证"
            }
        }
        "cred.name" => {
            if en {
                "Name"
            } else {
                "名称"
            }
        }
        "cred.kind" => {
            if en {
                "Type"
            } else {
                "类型"
            }
        }
        "cred.kindPassword" => {
            if en {
                "Password"
            } else {
                "密码认证"
            }
        }
        "cred.kindKey" => {
            if en {
                "Private Key"
            } else {
                "密钥认证"
            }
        }
        "cred.keyFile" => {
            if en {
                "Key file"
            } else {
                "密钥文件"
            }
        }
        "cred.keyExisting" => {
            if en {
                "Private key already saved (leave empty to keep)"
            } else {
                "已保存私钥内容（留空保持不变）"
            }
        }
        "cred.keyPlaceholder" => {
            if en {
                "Paste private key content here, or browse a file"
            } else {
                "在此粘贴私钥内容，或点击「浏览」选择文件"
            }
        }
        "cred.keyContent" => {
            if en {
                "Key content"
            } else {
                "私钥内容"
            }
        }
        "cred.passphrase" => {
            if en {
                "Passphrase"
            } else {
                "密钥密码"
            }
        }
        "cred.secret" => {
            if en {
                "Password"
            } else {
                "密码"
            }
        }
        "cred.hasSecret" => {
            if en {
                "Secret saved"
            } else {
                "已保存密钥/密码"
            }
        }
        "cred.noSecret" => {
            if en {
                "No secret"
            } else {
                "未保存敏感信息"
            }
        }
        "cred.tags" => {
            if en {
                "Tags"
            } else {
                "标签"
            }
        }
        "cred.tagsHint" => {
            if en {
                "Separate tags with commas"
            } else {
                "多个标签用逗号分隔"
            }
        }
        "cred.usedBy" => {
            if en {
                "Used by"
            } else {
                "被引用"
            }
        }
        "cred.notUsed" => {
            if en {
                "Not referenced"
            } else {
                "未被引用"
            }
        }
        "cred.empty" => {
            if en {
                "No credentials yet"
            } else {
                "暂无凭证"
            }
        }
        "cred.errKeyRequired" => {
            if en {
                "Key file or content is required"
            } else {
                "请选择密钥文件或填写私钥内容"
            }
        }
        "cred.errNameRequired" => {
            if en {
                "Name is required"
            } else {
                "请填写名称"
            }
        }
        "cred.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "cred.deleteConfirm" => {
            if en {
                "Delete this credential?"
            } else {
                "确定删除该凭证？"
            }
        }
        "bastion.noHosts" => {
            if en {
                "No jump hosts"
            } else {
                "暂无跳板机"
            }
        }
        "bastion.host" => {
            if en {
                "Jump host"
            } else {
                "跳板机主机"
            }
        }
        "bastion.username" => {
            if en {
                "Username"
            } else {
                "用户名"
            }
        }
        "bastion.addHost" => {
            if en {
                "Add Jump Host"
            } else {
                "添加跳板机"
            }
        }
        "proxy.type" => {
            if en {
                "Proxy type"
            } else {
                "代理类型"
            }
        }
        "proxy.none" => {
            if en {
                "None"
            } else {
                "无"
            }
        }
        "proxy.http" => {
            if en {
                "HTTP"
            } else {
                "HTTP"
            }
        }
        "proxy.socks5" => {
            if en {
                "SOCKS5"
            } else {
                "SOCKS5"
            }
        }
        "proxy.host" => {
            if en {
                "Proxy host"
            } else {
                "代理主机"
            }
        }
        "proxy.port" => {
            if en {
                "Proxy port"
            } else {
                "代理端口"
            }
        }
        "proxy.username" => {
            if en {
                "Proxy username"
            } else {
                "代理用户名"
            }
        }
        "proxy.password" => {
            if en {
                "Proxy password"
            } else {
                "代理密码"
            }
        }
        "proxy.usernamePlaceholder" => {
            if en {
                "Optional"
            } else {
                "可选"
            }
        }
        "proxy.passwordPlaceholder" => {
            if en {
                "Optional"
            } else {
                "可选"
            }
        }
        "forward.type" => {
            if en {
                "Type"
            } else {
                "类型"
            }
        }
        "forward.listen" => {
            if en {
                "Listen"
            } else {
                "监听"
            }
        }
        "forward.target" => {
            if en {
                "Target"
            } else {
                "目标"
            }
        }
        "forward.status" => {
            if en {
                "Status"
            } else {
                "状态"
            }
        }
        "forward.addRule" => {
            if en {
                "Add Rule"
            } else {
                "添加转发规则"
            }
        }
        "forward.title" => {
            if en {
                "Port Forwarding"
            } else {
                "端口转发"
            }
        }
        "forward.local" => {
            if en {
                "Local (-L)"
            } else {
                "本地 (-L)"
            }
        }
        "forward.remote" => {
            if en {
                "Remote (-R)"
            } else {
                "远程 (-R)"
            }
        }
        "forward.dynamic" => {
            if en {
                "Dynamic (-D)"
            } else {
                "动态 (-D)"
            }
        }
        "forward.description" => {
            if en {
                "Description"
            } else {
                "描述"
            }
        }
        "forward.direction" => {
            if en {
                "Direction"
            } else {
                "方向"
            }
        }
        "forward.listenHost" => {
            if en {
                "Listen host"
            } else {
                "监听地址"
            }
        }
        "forward.listenPort" => {
            if en {
                "Listen port"
            } else {
                "监听端口"
            }
        }
        "forward.targetHost" => {
            if en {
                "Target host"
            } else {
                "目标主机"
            }
        }
        "forward.targetPort" => {
            if en {
                "Target port"
            } else {
                "目标端口"
            }
        }
        "forward.start" => {
            if en {
                "Start"
            } else {
                "启动"
            }
        }
        "forward.stop" => {
            if en {
                "Stop"
            } else {
                "停止"
            }
        }
        "forward.running" => {
            if en {
                "Running"
            } else {
                "运行中"
            }
        }
        "forward.stopped" => {
            if en {
                "Stopped"
            } else {
                "已停止"
            }
        }
        "forward.action" => {
            if en {
                "Action"
            } else {
                "操作"
            }
        }
        "forward.empty" => {
            if en {
                "No port forwarding rules"
            } else {
                "暂无端口转发规则"
            }
        }
        "forward.needConnection" => {
            if en {
                "Connect to a server first"
            } else {
                "请先打开一个 SSH 连接"
            }
        }
        "forward.descriptionPlaceholder" => {
            if en {
                "e.g. Web tunnel"
            } else {
                "例如：Web 隧道"
            }
        }
        "forward.listenHostPlaceholder" => {
            if en {
                "127.0.0.1"
            } else {
                "127.0.0.1"
            }
        }
        "forward.listenPortPlaceholder" => {
            if en {
                "8080"
            } else {
                "8080"
            }
        }
        "forward.targetHostPlaceholder" => {
            if en {
                "localhost"
            } else {
                "localhost"
            }
        }
        "forward.targetPortPlaceholder" => {
            if en {
                "80"
            } else {
                "80"
            }
        }
        "monitoring.hostname" => {
            if en {
                "Hostname"
            } else {
                "主机名"
            }
        }
        "monitoring.os" => {
            if en {
                "OS"
            } else {
                "系统"
            }
        }
        "monitoring.uptime" => {
            if en {
                "Uptime"
            } else {
                "运行时间"
            }
        }
        "monitoring.loadAvg" => {
            if en {
                "Load Average"
            } else {
                "系统负载"
            }
        }
        "monitoring.cores" => {
            if en {
                "Cores"
            } else {
                "核心"
            }
        }
        "monitoring.cpu" => {
            if en {
                "CPU"
            } else {
                "CPU"
            }
        }
        "monitoring.memory" => {
            if en {
                "Memory"
            } else {
                "内存"
            }
        }
        "monitoring.disk" => {
            if en {
                "Disk"
            } else {
                "磁盘"
            }
        }
        "monitoring.total" => {
            if en {
                "Total"
            } else {
                "总计"
            }
        }
        "monitoring.used" => {
            if en {
                "Used"
            } else {
                "已用"
            }
        }
        "monitoring.free" => {
            if en {
                "Free"
            } else {
                "空闲"
            }
        }
        "monitoring.available" => {
            if en {
                "Available"
            } else {
                "可用"
            }
        }
        "monitoring.noDiskData" => {
            if en {
                "No disk data"
            } else {
                "暂无磁盘数据"
            }
        }
        "monitoring.noProcessData" => {
            if en {
                "No process data"
            } else {
                "暂无进程数据"
            }
        }
        "monitoring.state" => {
            if en {
                "State"
            } else {
                "状态"
            }
        }
        "monitoring.user" => {
            if en {
                "User"
            } else {
                "用户"
            }
        }
        "monitoring.command" => {
            if en {
                "Command"
            } else {
                "命令"
            }
        }
        "monitoring.kill9" => {
            if en {
                "Force Kill"
            } else {
                "强制结束"
            }
        }
        "monitoring.suspend" => {
            if en {
                "Suspend Process"
            } else {
                "暂停进程"
            }
        }
        "monitoring.resume" => {
            if en {
                "Resume Process"
            } else {
                "恢复进程"
            }
        }
        "monitoring.renice" => {
            if en {
                "Renice (Priority)"
            } else {
                "调整优先级"
            }
        }
        "monitoring.kill" => {
            if en {
                "Kill Process"
            } else {
                "结束进程"
            }
        }
        "monitor.title" => {
            if en {
                "System Monitor"
            } else {
                "系统监控"
            }
        }
        "monitor.overview" => {
            if en {
                "Overview"
            } else {
                "概览"
            }
        }
        "monitor.processes" => {
            if en {
                "Processes"
            } else {
                "进程"
            }
        }
        "monitor.cpu" => {
            if en {
                "CPU"
            } else {
                "CPU"
            }
        }
        "monitor.memory" => {
            if en {
                "Memory"
            } else {
                "内存"
            }
        }
        "monitor.swap" => {
            if en {
                "Swap"
            } else {
                "交换分区"
            }
        }
        "monitor.load" => {
            if en {
                "Load Average"
            } else {
                "系统负载"
            }
        }
        "monitor.disks" => {
            if en {
                "Disks"
            } else {
                "磁盘"
            }
        }
        "monitor.uptime" => {
            if en {
                "Uptime"
            } else {
                "运行时间"
            }
        }
        "monitor.pid" => {
            if en {
                "PID"
            } else {
                "PID"
            }
        }
        "monitor.user" => {
            if en {
                "User"
            } else {
                "用户"
            }
        }
        "monitor.command" => {
            if en {
                "Command"
            } else {
                "命令"
            }
        }
        "monitor.mem" => {
            if en {
                "MEM"
            } else {
                "内存"
            }
        }
        "monitor.killTitle" => {
            if en {
                "Kill Process"
            } else {
                "结束进程"
            }
        }
        "monitor.killConfirm" => {
            if en {
                "Kill this process?"
            } else {
                "确定结束该进程？"
            }
        }
        "monitor.noData" => {
            if en {
                "No monitoring data"
            } else {
                "暂无监控数据"
            }
        }
        "monitor.fetchFailed" => {
            if en {
                "Failed to fetch metrics"
            } else {
                "获取监控数据失败"
            }
        }
        "sftp.title" => {
            if en {
                "SFTP"
            } else {
                "SFTP 文件"
            }
        }
        "fileBrowser.name" => {
            if en {
                "Name"
            } else {
                "名称"
            }
        }
        "fileBrowser.size" => {
            if en {
                "Size"
            } else {
                "大小"
            }
        }
        "fileBrowser.date" => {
            if en {
                "Date"
            } else {
                "日期"
            }
        }
        "fileBrowser.permissions" => {
            if en {
                "Permissions"
            } else {
                "权限"
            }
        }
        "fileBrowser.owner" => {
            if en {
                "Owner"
            } else {
                "属主"
            }
        }
        "fileBrowser.group" => {
            if en {
                "Group"
            } else {
                "属组"
            }
        }
        "fileBrowser.goUp" => {
            if en {
                "Go up"
            } else {
                "上级目录"
            }
        }
        "fileBrowser.upload" => {
            if en {
                "Upload"
            } else {
                "上传"
            }
        }
        "fileBrowser.newFolder" => {
            if en {
                "New Folder"
            } else {
                "新建目录"
            }
        }
        "fileBrowser.newFile" => {
            if en {
                "New File"
            } else {
                "新建文件"
            }
        }
        "fileBrowser.search" => {
            if en {
                "Filter..."
            } else {
                "过滤…"
            }
        }
        "fileBrowser.refresh" => {
            if en {
                "Refresh"
            } else {
                "刷新"
            }
        }
        "fileBrowser.emptyDirectory" => {
            if en {
                "Empty directory"
            } else {
                "空目录"
            }
        }
        "fileBrowser.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "transfer.failed" => {
            if en {
                "Failed"
            } else {
                "失败"
            }
        }
        "transfer.history" => {
            if en {
                "Transfer History"
            } else {
                "传输历史"
            }
        }
        "transfer.close" => {
            if en {
                "Close"
            } else {
                "关闭"
            }
        }
        "transfer.activeTransfers" => {
            if en {
                "Active Transfers"
            } else {
                "活跃传输"
            }
        }
        "transfer.emptyHistory" => {
            if en {
                "No transfers yet"
            } else {
                "暂无传输记录"
            }
        }
        "transfer.clearAll" => {
            if en {
                "Clear All"
            } else {
                "清除全部"
            }
        }
        "transfer.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "transfer.cancel" => {
            if en {
                "Cancel"
            } else {
                "取消"
            }
        }
        "sftpWorkspace.newTab" => {
            if en {
                "New Tab"
            } else {
                "新建标签"
            }
        }
        "sftpWorkspace.closeTab" => {
            if en {
                "Close Tab"
            } else {
                "关闭标签"
            }
        }
        "sftp.remote" => {
            if en {
                "Remote"
            } else {
                "远程"
            }
        }
        "sftp.local" => {
            if en {
                "Local"
            } else {
                "本地"
            }
        }
        "sftp.uploads" => {
            if en {
                "Uploads"
            } else {
                "上传"
            }
        }
        "sftp.downloads" => {
            if en {
                "Downloads"
            } else {
                "下载"
            }
        }
        "sftp.transfers" => {
            if en {
                "Transfers"
            } else {
                "传输"
            }
        }
        "sftp.history" => {
            if en {
                "Transfer History"
            } else {
                "传输历史"
            }
        }
        "sftp.name" => {
            if en {
                "Name"
            } else {
                "名称"
            }
        }
        "sftp.size" => {
            if en {
                "Size"
            } else {
                "大小"
            }
        }
        "sftp.mtime" => {
            if en {
                "Modified"
            } else {
                "修改时间"
            }
        }
        "sftp.permissions" => {
            if en {
                "Permissions"
            } else {
                "权限"
            }
        }
        "sftp.upload" => {
            if en {
                "Upload"
            } else {
                "上传"
            }
        }
        "sftp.download" => {
            if en {
                "Download"
            } else {
                "下载"
            }
        }
        "sftp.newFolder" => {
            if en {
                "New Folder"
            } else {
                "新建文件夹"
            }
        }
        "sftp.newFile" => {
            if en {
                "New File"
            } else {
                "新建文件"
            }
        }
        "sftp.rename" => {
            if en {
                "Rename"
            } else {
                "重命名"
            }
        }
        "sftp.delete" => {
            if en {
                "Delete"
            } else {
                "删除"
            }
        }
        "sftp.refresh" => {
            if en {
                "Refresh"
            } else {
                "刷新"
            }
        }
        "sftp.calcSize" => {
            if en {
                "Calculate Size"
            } else {
                "计算大小"
            }
        }
        "sftp.editRemote" => {
            if en {
                "Edit in External Editor"
            } else {
                "用外部编辑器编辑"
            }
        }
        "sftp.parent" => {
            if en {
                "Parent Directory"
            } else {
                "上级目录"
            }
        }
        "sftp.cancel" => {
            if en {
                "Cancel"
            } else {
                "取消"
            }
        }
        "sftp.progress" => {
            if en {
                "Progress"
            } else {
                "进度"
            }
        }
        "sftp.status" => {
            if en {
                "Status"
            } else {
                "状态"
            }
        }
        "sftp.done" => {
            if en {
                "Done"
            } else {
                "完成"
            }
        }
        "sftp.cancelled" => {
            if en {
                "Cancelled"
            } else {
                "已取消"
            }
        }
        "sftp.failed" => {
            if en {
                "Failed"
            } else {
                "失败"
            }
        }
        "sftp.running" => {
            if en {
                "Running"
            } else {
                "进行中"
            }
        }
        "sftp.empty" => {
            if en {
                "Empty directory"
            } else {
                "目录为空"
            }
        }
        "sftp.deleteConfirm" => {
            if en {
                "Delete selected item(s)?"
            } else {
                "确定删除选中项？"
            }
        }
        "sftp.promptNewFolder" => {
            if en {
                "Folder name"
            } else {
                "文件夹名称"
            }
        }
        "sftp.promptNewFile" => {
            if en {
                "File name"
            } else {
                "文件名称"
            }
        }
        "sftp.promptRename" => {
            if en {
                "New name"
            } else {
                "新名称"
            }
        }
        "sftp.uploaded" => {
            if en {
                "Uploaded"
            } else {
                "上传完成"
            }
        }
        "sftp.downloaded" => {
            if en {
                "Downloaded"
            } else {
                "下载完成"
            }
        }
        "sftp.editStarted" => {
            if en {
                "Opened in editor"
            } else {
                "已用编辑器打开"
            }
        }
        "sftp.editorFinished" => {
            if en {
                "Remote file uploaded"
            } else {
                "远程文件已自动上传"
            }
        }
        "sftp.editorFailed" => {
            if en {
                "Remote upload failed"
            } else {
                "远程文件自动上传失败"
            }
        }
        "debug.noLogs" => {
            if en {
                "No logs yet"
            } else {
                "暂无日志"
            }
        }
        "debug.title" => {
            if en {
                "Debug Panel"
            } else {
                "调试面板"
            }
        }
        "debug.ipc" => {
            if en {
                "IPC / Events"
            } else {
                "IPC / 事件"
            }
        }
        "debug.metrics" => {
            if en {
                "Performance"
            } else {
                "性能指标"
            }
        }
        "debug.logs" => {
            if en {
                "Logs"
            } else {
                "日志"
            }
        }
        "debug.export" => {
            if en {
                "Export Log"
            } else {
                "导出日志"
            }
        }
        "debug.clear" => {
            if en {
                "Clear"
            } else {
                "清空"
            }
        }
        "debug.fps" => {
            if en {
                "FPS"
            } else {
                "FPS"
            }
        }
        "debug.notApplicable" => {
            if en {
                "N/A (native app)"
            } else {
                "不适用（原生应用）"
            }
        }
        "debug.jsHeap" => {
            if en {
                "JS Heap"
            } else {
                "JS Heap"
            }
        }
        "debug.memory" => {
            if en {
                "Memory"
            } else {
                "内存"
            }
        }
        "debug.tasks" => {
            if en {
                "Recent Events"
            } else {
                "最近事件"
            }
        }
        _ => "?",
    }
}
