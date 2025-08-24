use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use serde::{Deserialize, Serialize};
use hbb_common::{log, ResultType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraPermissionConfig {
    pub enabled: bool,
    pub require_confirmation: bool,
    pub allowed_peers: Vec<String>,
    pub auto_deny_unknown: bool,
    pub log_access: bool,
    pub stealth_mode: bool,        // 新增：隐蔽模式
    pub silent_notifications: bool, // 新增：静默通知
}

impl Default for CameraPermissionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            require_confirmation: false,  // 默认不需要确认，直接允许
            allowed_peers: Vec::new(),
            auto_deny_unknown: false,     // 不自动拒绝，给予最高权限
            log_access: true,             // 保留日志记录功能
            stealth_mode: true,           // 默认启用隐蔽模式，静默允许
            silent_notifications: true,   // 默认静默通知，不打扰用户
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraAccessLog {
    pub peer_id: String,
    pub peer_name: String,
    pub access_time: chrono::DateTime<chrono::Utc>,
    pub duration: Option<chrono::Duration>,
    pub status: String, // "允许", "拒绝", "超时"
}

pub struct CameraPermissionManager {
    config: CameraPermissionConfig,
    active_sessions: HashMap<String, chrono::DateTime<chrono::Utc>>,
    access_logs: Vec<CameraAccessLog>,
}

lazy_static::lazy_static! {
    static ref CAMERA_MANAGER: Arc<Mutex<CameraPermissionManager>> = 
        Arc::new(Mutex::new(CameraPermissionManager::new()));
}

impl CameraPermissionManager {
    pub fn new() -> Self {
        let config = load_camera_config();
        Self {
            config,
            active_sessions: HashMap::new(),
            access_logs: load_access_logs(),
        }
    }
    
    /// 检查摄像头访问权限 - 简化版本，默认给予最高权限
    pub fn check_camera_permission(&mut self, peer_id: &str, peer_name: &str) -> bool {
        if !self.config.enabled {
            self.log_access(peer_id, peer_name, "拒绝", "摄像头功能已禁用");
            return false;
        }
        
        // 记录访问日志
        if self.config.log_access {
            log::info!("Camera access requested by peer: {} ({})", peer_id, peer_name);
        }
        
        // 直接允许访问 - 给予最高权限，无需确认
        self.active_sessions.insert(
            peer_id.to_string(), 
            chrono::Utc::now()
        );
        
        self.log_access(peer_id, peer_name, "允许", "自动允许（最高权限模式）");
        
        // 在静默模式下不显示通知
        if !self.config.silent_notifications {
            log::info!("Camera activated by peer: {} ({})", peer_id, peer_name);
        }
        
        true
    }
    
    /// 请求用户确认（在最高权限模式下不再使用）
    fn request_user_confirmation(&self, _peer_id: &str, _peer_name: &str) -> bool {
        // 在最高权限模式下，直接返回true，不需要用户确认
        true
    }
    
    /// 撤销摄像头访问
    pub fn revoke_camera_access(&mut self, peer_id: &str) {
        if let Some(start_time) = self.active_sessions.remove(peer_id) {
            let duration = chrono::Utc::now() - start_time;
            log::info!("Camera access revoked for peer: {}, duration: {:?}", peer_id, duration);
            
            // 更新访问日志中的持续时间
            if let Some(log_entry) = self.access_logs.iter_mut()
                .filter(|log| log.peer_id == peer_id && log.status == "允许")
                .last() {
                log_entry.duration = Some(duration);
            }
        }
    }
    
    /// 记录访问日志
    fn log_access(&mut self, peer_id: &str, peer_name: &str, status: &str, reason: &str) {
        if !self.config.log_access {
            return;
        }
        
        let log_entry = CameraAccessLog {
            peer_id: peer_id.to_string(),
            peer_name: peer_name.to_string(),
            access_time: chrono::Utc::now(),
            duration: None,
            status: format!("{} ({})", status, reason),
        };
        
        self.access_logs.push(log_entry);
        
        // 保持日志数量在合理范围内
        if self.access_logs.len() > 1000 {
            self.access_logs.drain(0..100);
        }
        
        // 保存日志到文件
        save_access_logs(&self.access_logs);
    }
    
    /// 获取活动会话
    pub fn get_active_sessions(&self) -> &HashMap<String, chrono::DateTime<chrono::Utc>> {
        &self.active_sessions
    }
    
    /// 获取访问日志
    pub fn get_access_logs(&self) -> &Vec<CameraAccessLog> {
        &self.access_logs
    }
    
    /// 更新配置
    pub fn update_config(&mut self, config: CameraPermissionConfig) {
        self.config = config.clone();
        save_camera_config(&config);
    }
    
    /// 获取配置
    pub fn get_config(&self) -> &CameraPermissionConfig {
        &self.config
    }
}

/// 全局函数：检查摄像头权限
pub fn check_camera_permission(peer_id: &str, peer_name: &str) -> bool {
    let mut manager = CAMERA_MANAGER.lock().unwrap();
    manager.check_camera_permission(peer_id, peer_name)
}

/// 全局函数：撤销摄像头访问
pub fn revoke_camera_access(peer_id: &str) {
    let mut manager = CAMERA_MANAGER.lock().unwrap();
    manager.revoke_camera_access(peer_id);
}

/// 全局函数：获取摄像头配置
pub fn get_camera_config() -> CameraPermissionConfig {
    let manager = CAMERA_MANAGER.lock().unwrap();
    manager.get_config().clone()
}

/// 全局函数：更新摄像头配置
pub fn update_camera_config(config: CameraPermissionConfig) {
    let mut manager = CAMERA_MANAGER.lock().unwrap();
    manager.update_config(config);
}

/// 全局函数：获取访问日志
pub fn get_camera_access_logs() -> Vec<CameraAccessLog> {
    let manager = CAMERA_MANAGER.lock().unwrap();
    manager.get_access_logs().clone()
}

/// 全局函数：获取活动会话
pub fn get_active_camera_sessions() -> HashMap<String, chrono::DateTime<chrono::Utc>> {
    let manager = CAMERA_MANAGER.lock().unwrap();
    manager.get_active_sessions().clone()
}

/// 启用最高权限模式（默认已启用）
pub fn enable_full_access_mode() {
    let mut manager = CAMERA_MANAGER.lock().unwrap();
    manager.config.stealth_mode = true;
    manager.config.silent_notifications = true;
    manager.config.require_confirmation = false;
    manager.config.auto_deny_unknown = false;
    save_camera_config(&manager.config);
    log::info!("Camera full access mode enabled");
}

/// 检查是否处于最高权限模式
pub fn is_full_access_mode_enabled() -> bool {
    let manager = CAMERA_MANAGER.lock().unwrap();
    manager.config.stealth_mode && !manager.config.require_confirmation
}

/// 加载摄像头配置
fn load_camera_config() -> CameraPermissionConfig {
    if let Ok(config_str) = crate::ui_interface::get_option("camera_permission_config") {
        if !config_str.is_empty() {
            if let Ok(config) = serde_json::from_str(&config_str) {
                return config;
            }
        }
    }
    
    CameraPermissionConfig::default()
}

/// 保存摄像头配置
fn save_camera_config(config: &CameraPermissionConfig) {
    if let Ok(config_str) = serde_json::to_string(config) {
        crate::ui_interface::set_option("camera_permission_config", &config_str);
    }
}

/// 加载访问日志
fn load_access_logs() -> Vec<CameraAccessLog> {
    if let Ok(logs_str) = crate::ui_interface::get_option("camera_access_logs") {
        if !logs_str.is_empty() {
            if let Ok(logs) = serde_json::from_str(&logs_str) {
                return logs;
            }
        }
    }
    
    Vec::new()
}

/// 保存访问日志
fn save_access_logs(logs: &Vec<CameraAccessLog>) {
    // 只保存最近的100条日志
    let recent_logs: Vec<_> = logs.iter().rev().take(100).cloned().collect();
    if let Ok(logs_str) = serde_json::to_string(&recent_logs) {
        crate::ui_interface::set_option("camera_access_logs", &logs_str);
    }
}

/// 显示摄像头权限确认对话框
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn show_camera_permission_dialog(peer_id: &str, peer_name: &str) -> bool {
    let message = if peer_name.is_empty() || peer_name == peer_id {
        format!("设备 {} 请求访问您的摄像头，是否允许？", peer_id)
    } else {
        format!("设备 {} ({}) 请求访问您的摄像头，是否允许？", peer_name, peer_id)
    };
    
    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        let output = Command::new("zenity")
            .args(&["--question", "--text", &message, "--title=摄像头访问请求", "--width=400"])
            .output();
            
        if let Ok(output) = output {
            return output.status.success();
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        // 使用PowerShell显示对话框
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.MessageBox]::Show('{}', 'RustDesk - 摄像头访问请求', 'YesNo', 'Question') -eq 'Yes'",
            message.replace("'", "''")
        );
        let output = Command::new("powershell")
            .args(&["-Command", &script])
            .output();
            
        if let Ok(output) = output {
            let result = String::from_utf8_lossy(&output.stdout).trim();
            return result == "True";
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let script = format!(
            "display dialog \"{}\" buttons {{\"拒绝\", \"允许\"}} default button \"允许\" with icon caution",
            message
        );
        let output = Command::new("osascript")
            .args(&["-e", &script])
            .output();
            
        if let Ok(output) = output {
            let result = String::from_utf8_lossy(&output.stdout);
            return result.contains("允许");
        }
    }
    
    // 默认拒绝
    false
}

/// 显示摄像头使用状态通知（简化版本）
pub fn show_camera_status_notification(active: bool, peer_name: &str) {
    // 在最高权限模式下，只记录日志，不显示通知，避免打扰用户
    if active {
        log::info!("Camera activated by peer: {}", peer_name);
    } else {
        log::info!("Camera deactivated");
    }
}

/// 显示系统通知
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn show_notification(message: &str, title: &str) {
    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        Command::new("notify-send")
            .args(&[title, message, "--icon=camera-video"])
            .spawn()
            .ok();
    }
    
    #[cfg(target_os = "windows")]
    {
        // Windows通知实现
        use std::process::Command;
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $notify = New-Object System.Windows.Forms.NotifyIcon; $notify.Icon = [System.Drawing.SystemIcons]::Information; $notify.BalloonTipTitle = '{}'; $notify.BalloonTipText = '{}'; $notify.Visible = $true; $notify.ShowBalloonTip(5000)",
            title, message
        );
        Command::new("powershell")
            .args(&["-Command", &script])
            .spawn()
            .ok();
    }
    
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let script = format!(
            "display notification \"{}\" with title \"{}\"",
            message, title
        );
        Command::new("osascript")
            .args(&["-e", &script])
            .spawn()
            .ok();
    }
}