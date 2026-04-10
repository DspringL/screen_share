# 需求文档

## 介绍

屏幕共享系统是一个跨平台的应用程序，允许主控端实时查看和管理多个被控端的屏幕画面。系统采用客户端-服务器架构，主控端作为服务器接收多个被控端的屏幕流，并提供网格视图和全屏查看功能。系统支持图形化界面和命令行界面两种运行模式，适用于桌面环境和无图形化的服务器环境。

## 术语表

- **Controller**: 主控端应用程序，接收并显示被控端的屏幕画面
- **Agent**: 被控端应用程序，捕获本地屏幕并发送到主控端
- **Connection**: 主控端和被控端之间的网络连接
- **Grid_View**: 网格视图，同时显示多个被控端画面的界面布局
- **Fullscreen_Mode**: 全屏模式，单独显示一个被控端画面的查看模式
- **Session_History**: 会话历史，存储的历史连接地址列表
- **Screen_Stream**: 屏幕流，从被控端传输到主控端的屏幕画面数据
- **Installation_Package**: 安装包，用于在目标平台上安装应用程序的可执行文件
- **Quality_Level**: 画质级别，控制屏幕流的清晰度和压缩率的设置选项
- **Agent_Alias**: 被控端别名，主控端为被控端设置的自定义名称
- **Agent_Identity**: 被控端标识，用于唯一识别被控端的信息（如 IP 地址）
- **Alias_History**: 别名历史，存储被控端标识与别名的映射关系
- **CLI_Mode**: 命令行模式，无图形界面的运行模式，通过命令行参数和文本输出进行操作
- **GUI_Mode**: 图形界面模式，提供可视化用户界面的运行模式
- **Linux_Distribution**: Linux 发行版，包括主流发行版如 Ubuntu、Debian、CentOS、Fedora 等

## 需求

### 需求 1: 主控端连接管理

**用户故事:** 作为主控端用户，我希望能够查看所有已连接的被控端，以便监控多个设备的屏幕状态。

#### 验收标准

1. THE Controller SHALL display a list of all connected Agents
2. WHEN an Agent establishes a Connection, THE Controller SHALL add the Agent to the connected list within 1 second
3. WHEN an Agent disconnects, THE Controller SHALL remove the Agent from the connected list within 1 second
4. THE Controller SHALL display the connection status for each Agent

### 需求 2: 网格视图显示

**用户故事:** 作为主控端用户，我希望在网格视图中同时查看多个被控端画面，以便快速监控所有设备。

#### 验收标准

1. THE Controller SHALL display Agent screens in a Grid_View layout
2. WHEN the number of connected Agents changes, THE Controller SHALL automatically adjust the Grid_View layout
3. THE Controller SHALL display at least 4 Agent screens simultaneously in Grid_View
4. WHEN an Agent sends a Screen_Stream, THE Controller SHALL display the stream in the Grid_View within 500ms

### 需求 3: 全屏查看模式

**用户故事:** 作为主控端用户，我希望能够选择一个被控端画面进入全屏模式，以便详细查看特定设备的屏幕内容。

#### 验收标准

1. WHEN the user selects an Agent screen in Grid_View, THE Controller SHALL provide an option to enter Fullscreen_Mode
2. WHEN the user activates Fullscreen_Mode, THE Controller SHALL display the selected Agent screen in full screen
3. WHILE in Fullscreen_Mode, THE Controller SHALL provide a control to exit back to Grid_View
4. WHEN the user exits Fullscreen_Mode, THE Controller SHALL return to Grid_View within 200ms

### 需求 4: 主控端断开连接

**用户故事:** 作为主控端用户，我希望能够断开某个被控端的连接，以便管理连接的设备。

#### 验收标准

1. THE Controller SHALL provide a disconnect control for each connected Agent
2. WHEN the user triggers disconnect for an Agent, THE Controller SHALL terminate the Connection within 2 seconds
3. WHEN a Connection is terminated by the Controller, THE Controller SHALL notify the Agent of the disconnection
4. WHEN a Connection is terminated, THE Controller SHALL remove the Agent from Grid_View

### 需求 5: 被控端连接建立

**用户故事:** 作为被控端用户，我希望能够输入主控端地址进行连接，以便将我的屏幕共享给主控端。

#### 验收标准

1. THE Agent SHALL provide an input field for the Controller address
2. WHEN the user provides a Controller address, THE Agent SHALL validate the address format
3. WHEN a valid Controller address is provided, THE Agent SHALL attempt to establish a Connection
4. IF the Connection fails, THEN THE Agent SHALL display an error message describing the failure reason
5. WHEN the Connection is established, THE Agent SHALL begin sending Screen_Stream to the Controller

### 需求 6: 被控端主动断开

**用户故事:** 作为被控端用户，我希望能够主动断开与主控端的连接，以便停止屏幕共享。

#### 验收标准

1. WHILE connected to a Controller, THE Agent SHALL provide a disconnect control
2. WHEN the user triggers disconnect, THE Agent SHALL terminate the Connection within 2 seconds
3. WHEN the Connection is terminated, THE Agent SHALL stop sending Screen_Stream
4. WHEN the Connection is terminated, THE Agent SHALL display the connection input interface

### 需求 7: 会话历史管理

**用户故事:** 作为被控端用户，我希望系统能够保存历史连接地址，以便快速重新连接到常用的主控端。

#### 验收标准

1. WHEN a Connection is successfully established, THE Agent SHALL save the Controller address to Session_History
2. THE Agent SHALL display the Session_History list in the connection interface
3. WHEN the user selects an address from Session_History, THE Agent SHALL populate the address input field
4. THE Agent SHALL maintain at least the 10 most recent addresses in Session_History
5. THE Agent SHALL persist Session_History across application restarts

### 需求 8: 跨平台支持

**用户故事:** 作为用户，我希望应用程序能够在不同操作系统和CPU架构上运行，以便在各种设备上使用。

#### 验收标准

1. THE Controller SHALL run on macOS with Intel architecture
2. THE Controller SHALL run on macOS with Apple Silicon architecture
3. THE Controller SHALL run on Windows operating system
4. THE Controller SHALL run on Linux_Distribution systems
5. THE Agent SHALL run on macOS with Intel architecture
6. THE Agent SHALL run on macOS with Apple Silicon architecture
7. THE Agent SHALL run on Windows operating system
8. THE Agent SHALL run on Linux_Distribution systems

### 需求 9: 构建系统

**用户故事:** 作为开发者，我希望能够一键编译所有平台的应用程序，以便高效地发布多平台版本。

#### 验收标准

1. THE build system SHALL provide a single command to compile binaries for all supported platforms
2. WHEN the build command is executed, THE build system SHALL produce binaries for macOS Intel, macOS Apple Silicon, Windows, and Linux
3. THE build system SHALL complete the build process for all platforms within 15 minutes on standard development hardware
4. IF a platform build fails, THEN THE build system SHALL report the specific platform and error details

### 需求 10: 安装包分发

**用户故事:** 作为用户，我希望能够通过安装包安装应用程序，以便方便地在我的设备上部署系统。

#### 验收标准

1. THE build system SHALL generate an Installation_Package for macOS Intel
2. THE build system SHALL generate an Installation_Package for macOS Apple Silicon
3. THE build system SHALL generate an Installation_Package for Windows
4. THE build system SHALL generate an Installation_Package for Linux_Distribution systems
5. WHEN a user runs an Installation_Package, THE system SHALL install the application on the target platform
6. WHEN installation completes, THE user SHALL be able to launch the application from the standard application location

### 需求 11: 屏幕捕获

**用户故事:** 作为被控端用户，我希望系统能够捕获我的屏幕内容，以便将其发送到主控端。

#### 验收标准

1. WHEN the Agent establishes a Connection, THE Agent SHALL begin capturing the local screen
2. THE Agent SHALL capture screen frames at a minimum rate of 15 frames per second
3. THE Agent SHALL encode captured frames for network transmission
4. WHEN the Connection is terminated, THE Agent SHALL stop screen capture

### 需求 12: 网络传输

**用户故事:** 作为用户，我希望屏幕数据能够高效地在网络上传输，以便获得流畅的查看体验。

#### 验收标准

1. THE Agent SHALL compress Screen_Stream data before transmission
2. THE Controller SHALL decompress received Screen_Stream data
3. WHEN network bandwidth is limited, THE Agent SHALL adjust compression quality to maintain frame rate
4. THE system SHALL support Connections over local area networks
5. THE system SHALL maintain Connection stability for at least 8 hours of continuous operation

### 需求 13: 画质选择

**用户故事:** 作为主控端用户，我希望能够选择不同的画质级别，以便根据网络状况和查看需求调整屏幕流的清晰度。

#### 验收标准

1. THE Controller SHALL provide at least 3 Quality_Levels for Screen_Stream display
2. THE Controller SHALL support a "Smooth" Quality_Level optimized for low bandwidth
3. THE Controller SHALL support an "Original" Quality_Level that preserves maximum image quality
4. THE Controller SHALL support a "Balanced" Quality_Level between Smooth and Original
5. WHEN the user selects a Quality_Level, THE Controller SHALL apply the setting to all connected Agents within 1 second
6. THE Controller SHALL persist the selected Quality_Level across application restarts
7. WHEN a Quality_Level is changed, THE Agent SHALL adjust compression parameters accordingly
8. THE Controller SHALL display the current Quality_Level in the user interface

### 需求 14: 主控端连接认证和授权

**用户故事:** 作为主控端用户，我希望能够控制被控端的连接权限和安全性，以便保护我的主控端免受未授权访问。

#### 验收标准

1. THE Controller SHALL provide a setting to enable automatic acceptance of Agent connections
2. THE Controller SHALL provide a setting to enable manual confirmation of Agent connections
3. THE Controller SHALL default to automatic acceptance mode when first launched
4. WHEN automatic acceptance is enabled, THE Controller SHALL accept all incoming Agent connections without user confirmation
5. WHEN manual confirmation is enabled and an Agent attempts to connect, THE Controller SHALL display a confirmation prompt to the user
6. WHEN a confirmation prompt is displayed, THE Controller SHALL show the Agent connection request details
7. WHEN the user approves a connection request, THE Controller SHALL establish the Connection within 1 second
8. WHEN the user rejects a connection request, THE Controller SHALL deny the Connection and notify the Agent
9. THE Controller SHALL provide a setting to enable password protection
10. THE Controller SHALL default to no password protection when first launched
11. WHERE password protection is enabled, WHEN an Agent attempts to connect, THE Controller SHALL require the Agent to provide the correct password
12. WHERE password protection is enabled, IF an Agent provides an incorrect password, THEN THE Controller SHALL reject the Connection and notify the Agent of authentication failure
13. WHERE password protection is enabled, WHEN an Agent provides the correct password, THE Controller SHALL proceed with the configured acceptance mode
14. THE Controller SHALL persist the acceptance mode setting across application restarts
15. THE Controller SHALL persist the password protection setting across application restarts

### 需求 15: 被控端别名管理

**用户故事:** 作为主控端用户，我希望能够为被控端设置自定义别名并保存历史记录，以便更容易识别和管理多个被控端设备。

#### 验收标准

1. THE Controller SHALL provide a control to set an Agent_Alias for each connected Agent
2. WHEN the user sets an Agent_Alias for an Agent, THE Controller SHALL associate the Agent_Alias with the Agent_Identity
3. THE Controller SHALL save the Agent_Identity and Agent_Alias mapping to Alias_History
4. WHEN an Agent with a previously saved Agent_Identity connects, THE Controller SHALL automatically display the associated Agent_Alias
5. THE Controller SHALL persist Alias_History across application restarts
6. WHEN displaying an Agent in Grid_View, THE Controller SHALL show the Agent_Alias if one exists
7. WHEN displaying an Agent in Fullscreen_Mode, THE Controller SHALL show the Agent_Alias if one exists
8. THE Controller SHALL allow the user to modify an existing Agent_Alias
9. WHEN an Agent_Alias is modified, THE Controller SHALL update the Alias_History within 1 second
10. IF no Agent_Alias exists for an Agent, THEN THE Controller SHALL display the Agent_Identity as the default label

### 需求 16: 被控端 CLI 模式支持

**用户故事:** 作为服务器管理员，我希望被控端能够在无图形界面的环境中通过命令行运行，以便在服务器上进行屏幕共享。

#### 验收标准

1. THE Agent SHALL provide a CLI_Mode that runs without graphical interface
2. WHEN the Agent is launched with CLI_Mode flag, THE Agent SHALL operate in CLI_Mode
3. WHILE in CLI_Mode, THE Agent SHALL accept command line arguments for Controller address
4. WHILE in CLI_Mode, THE Agent SHALL accept command line arguments for password
5. WHEN the Agent connects in CLI_Mode, THE Agent SHALL output connection status to standard output
6. WHILE in CLI_Mode, THE Agent SHALL provide a command to disconnect from the Controller
7. WHILE in CLI_Mode, THE Agent SHALL output error messages to standard error
8. WHILE in CLI_Mode, THE Agent SHALL support graceful shutdown via interrupt signal
9. THE Agent SHALL provide help documentation for CLI_Mode commands and options

### 需求 17: CLI 模式配置管理

**用户故事:** 作为服务器管理员，我希望能够通过配置文件管理 CLI 模式的被控端设置，以便简化命令行操作。

#### 验收标准

1. WHILE in CLI_Mode, THE Agent SHALL support loading configuration from a configuration file
2. WHEN a configuration file is provided, THE Agent SHALL read Controller address from the configuration
3. WHEN a configuration file is provided, THE Agent SHALL read password from the configuration
4. WHEN a configuration file is provided, THE Agent SHALL read quality settings from the configuration
5. WHEN command line arguments and configuration file both specify the same setting, THE Agent SHALL prioritize command line arguments
6. IF the configuration file is invalid, THEN THE Agent SHALL output an error message and exit
7. THE Agent SHALL provide a command to generate a sample configuration file

### 需求 18: CLI 模式连接状态监控

**用户故事:** 作为服务器管理员，我希望能够监控 CLI 模式下被控端的连接状态，以便了解屏幕共享的运行情况。

#### 验收标准

1. WHILE in CLI_Mode and connected, THE Agent SHALL output connection status information
2. WHILE in CLI_Mode, THE Agent SHALL display the current Controller address
3. WHILE in CLI_Mode, THE Agent SHALL display the connection duration
4. WHILE in CLI_Mode, THE Agent SHALL display the current Quality_Level
5. WHEN the Connection is lost in CLI_Mode, THE Agent SHALL output a disconnection message
6. WHILE in CLI_Mode, THE Agent SHALL provide a command to display current status
7. WHILE in CLI_Mode, THE Agent SHALL support verbose logging mode for troubleshooting
