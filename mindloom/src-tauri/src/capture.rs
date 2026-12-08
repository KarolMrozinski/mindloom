// src-tauri/src/capture.rs

use crate::db::{ContextRecord, insert_context_record};
use crate::privacy::redact_text;
use crate::llm::{process_context_with_lm_studio, LLMContext};
use crate::obsidian::{save_to_obsidian, ContextSummary};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::time::sleep;
use crate::config::Config;

#[cfg(target_os = "windows")]
use winapi::um::winuser::{GetForegroundWindow, GetWindowTextW, GetWindowTextLengthW};

#[derive(Debug)]
pub struct CaptureEngine {
    config: Arc<Config>,
}

impl CaptureEngine {
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    #[cfg(target_os = "windows")]
    pub fn get_active_window_info(&self) -> (String, String) {
        let hwnd = unsafe { GetForegroundWindow() };
        
        // Get window title
        let length = unsafe { GetWindowTextLengthW(hwnd) };
        if length > 0 {
            let mut buffer = vec![0u16; (length + 1) as usize];
            unsafe { 
                GetWindowTextW(hwnd, buffer.as_mut_ptr(), length + 1); 
            }
            
            // Convert wide string to UTF-8
            let title = String::from_utf16_lossy(&buffer[..length as usize]);
            let process_name = self.get_process_name_from_handle(hwnd);
            (title, process_name)
        } else {
            ("Unknown".to_string(), "unknown.exe".to_string())
        }
    }

    #[cfg(target_os = "windows")]
    fn get_process_name_from_handle(&self, hwnd: isize) -> String {
        use winapi::um::processthreadsapi::GetCurrentProcessId;
        use winapi::um::winnt::{PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
        use winapi::um::handleapi::INVALID_HANDLE_VALUE;

        // Get process ID
        let pid = unsafe { 
            let mut pid: u32 = 0;
            winapi::um::processthreadsapi::GetWindowThreadProcessId(hwnd, &mut pid);
            pid
        };

        // Open process to get executable name
        let handle = unsafe {
            winapi::um::processthreadsapi::OpenProcess(
                PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                0,
                pid
            )
        };
        
        if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
            let mut buffer = vec![0u16; 256];
            let result = unsafe { 
                winapi::um::psapi::GetModuleBaseNameW(
                    handle, 
                    std::ptr::null_mut(), 
                    buffer.as_mut_ptr(), 
                    buffer.len() as u32
                )
            };
            
            if result > 0 {
                let name = String::from_utf16_lossy(&buffer[..result as usize]);
                unsafe { winapi::um::handleapi::CloseHandle(handle); }
                return name;
            }
        }

        "unknown.exe".to_string()
    }

    pub async fn capture_screenshot(&self, window_title: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        // This would integrate with xcap crate to actually take screenshot
        // For now we return a placeholder path since implementation is stubbed
        
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or(Duration::from_secs(0))
            .as_secs();
            
        let filename = format!("screenshot_{}.png", timestamp);
        
        // In real implementation, this would save the screenshot to disk
        // and return the path for storage in DB
        
        Ok(Some(filename)) 
    }

    pub async fn capture_context(&self) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(target_os = "windows")]
        let (window_title, process_name) = self.get_active_window_info();

        // In a real implementation, we'd get clipboard content using arboard crate
        let clipboard_content = None; // Placeholder
        
        // Get the OCR'd text from screen capture  
        let ocr_text = "Sample extracted text from OCR".to_string();
        
        // Redact sensitive information
        let redacted_text = redact_text(&ocr_text, &self.config.excluded_apps);

        // Create context record for storage
        let record = ContextRecord {
            id: None,
            timestamp: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or(Duration::from_secs(0))
                .as_secs() as i64,
            window_title: window_title.clone(),
            process_name: process_name.clone(),
            screenshot_path: self.capture_screenshot(&window_title).await?,
            clipboard_content,
            extracted_text: redacted_text.clone(), // OCR'd + redacted content
            summary: None,  // Will be filled by LLM processing later
        };

        let conn = crate::db::establish_connection()?;
        insert_context_record(&conn, &record)?;

        // Process with LLM for analysis and categorization 
        let llm_context = LLMContext {
            window_title,
            process_name,
            extracted_text: redacted_text,
            clipboard_content,
        };

        let response = process_context_with_lm_studio(
            &llm_context, 
            &self.config.lm_studio_url
        ).await?;

        // Update the record with summary from LLM
        let mut updated_record = record;
        updated_record.summary = Some(response.content.clone());

        // Save to Obsidian using structured data from LLM response  
        if !response.entities.is_empty() || !response.response_type.is_empty() {
            let context_summary = ContextSummary {
                content_type: response.response_type,
                summary: response.content,
                entities: response.entities, 
            };

            save_to_obsidian(
                &context_summary,
                &self.config.obsidian_vault_path,
                &updated_record.window_title,
                &updated_record.process_name
            )?;
        }

        Ok(())
    }
}