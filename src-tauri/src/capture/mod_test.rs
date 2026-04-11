#[cfg(test)]
mod tests {
    use crate::capture::{RawFrame, DisplayInfo, QualityLevel, ScreenCapturer};

    #[test]
    fn test_raw_frame_creation() {
        let width = 1920;
        let height = 1080;
        let data = vec![0u8; (width * height * 4) as usize];
        let timestamp = 1000;

        let frame = RawFrame::new(width, height, data.clone(), timestamp);

        assert_eq!(frame.width, width);
        assert_eq!(frame.height, height);
        assert_eq!(frame.data.len(), data.len());
        assert_eq!(frame.timestamp, timestamp);
    }

    #[test]
    fn test_raw_frame_size() {
        let width = 1920;
        let height = 1080;
        let data = vec![0u8; (width * height * 4) as usize];
        let frame = RawFrame::new(width, height, data, 1000);

        assert_eq!(frame.size(), (width * height * 4) as usize);
    }

    #[test]
    fn test_raw_frame_is_valid() {
        let width = 1920;
        let height = 1080;
        
        // 有效的帧
        let valid_data = vec![0u8; (width * height * 4) as usize];
        let valid_frame = RawFrame::new(width, height, valid_data, 1000);
        assert!(valid_frame.is_valid());

        // 无效的帧（数据长度不匹配）
        let invalid_data = vec![0u8; 100];
        let invalid_frame = RawFrame::new(width, height, invalid_data, 1000);
        assert!(!invalid_frame.is_valid());
    }

    #[test]
    fn test_display_info_creation() {
        let width = 1920;
        let height = 1080;
        let name = "Primary Display".to_string();

        let display = DisplayInfo::new(width, height, name.clone());

        assert_eq!(display.width, width);
        assert_eq!(display.height, height);
        assert_eq!(display.name, name);
    }

    #[test]
    fn test_display_info_resolution() {
        let display = DisplayInfo::new(1920, 1080, "Test".to_string());
        assert_eq!(display.resolution(), "1920x1080");
    }

    #[test]
    fn test_quality_level_display() {
        assert_eq!(format!("{}", QualityLevel::Smooth), "smooth");
        assert_eq!(format!("{}", QualityLevel::Balanced), "balanced");
        assert_eq!(format!("{}", QualityLevel::Original), "original");
    }

    // macOS 平台测试
    #[cfg(target_os = "macos")]
    mod macos_tests {
        use super::*;
        use crate::capture::macos::MacOSCapturer;

        #[test]
        fn test_macos_capturer_creation() {
            // 测试创建 macOS 捕获器
            let result = MacOSCapturer::new();
            
            // 如果系统有显示器，应该成功创建
            // 注意：在 CI 环境中可能没有显示器，所以这个测试可能会失败
            if result.is_ok() {
                let capturer = result.unwrap();
                let display_info = capturer.get_display_info();
                
                // 验证显示信息
                assert!(display_info.width > 0);
                assert!(display_info.height > 0);
                assert!(!display_info.name.is_empty());
            }
        }

        #[test]
        fn test_macos_capturer_capture_frame() {
            // 测试捕获帧
            let result = MacOSCapturer::new();
            
            if let Ok(mut capturer) = result {
                let frame_result = capturer.capture_frame();
                
                if frame_result.is_ok() {
                    let frame = frame_result.unwrap();
                    
                    // 验证帧数据
                    assert!(frame.width > 0);
                    assert!(frame.height > 0);
                    assert!(frame.is_valid());
                    assert!(frame.timestamp > 0);
                    
                    // 验证数据大小
                    let expected_size = (frame.width * frame.height * 4) as usize;
                    assert_eq!(frame.data.len(), expected_size);
                }
            }
        }
    }

    // Windows 平台测试
    #[cfg(target_os = "windows")]
    mod windows_tests {
        use super::*;
        use crate::capture::windows::WindowsCapturer;

        #[test]
        fn test_windows_capturer_creation() {
            // 测试创建 Windows 捕获器
            let result = WindowsCapturer::new();
            
            // 如果系统有显示器，应该成功创建
            if result.is_ok() {
                let capturer = result.unwrap();
                let display_info = capturer.get_display_info();
                
                // 验证显示信息
                assert!(display_info.width > 0);
                assert!(display_info.height > 0);
                assert!(!display_info.name.is_empty());
            }
        }

        #[test]
        fn test_windows_capturer_capture_frame() {
            // 测试捕获帧
            let result = WindowsCapturer::new();
            
            if let Ok(mut capturer) = result {
                let frame_result = capturer.capture_frame();
                
                if frame_result.is_ok() {
                    let frame = frame_result.unwrap();
                    
                    // 验证帧数据
                    assert!(frame.width > 0);
                    assert!(frame.height > 0);
                    assert!(frame.is_valid());
                    assert!(frame.timestamp > 0);
                    
                    // 验证数据大小
                    let expected_size = (frame.width * frame.height * 4) as usize;
                    assert_eq!(frame.data.len(), expected_size);
                }
            }
        }
    }
}
