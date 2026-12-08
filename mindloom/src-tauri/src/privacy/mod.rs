// src-tauri/src/privacy/mod.rs

use regex::Regex;
use std::collections::HashSet;

pub fn redact_text(text: &str, excluded_apps: &[String]) -> String {
    let mut result = text.to_string();

    // Redaction patterns for common PII
    let redaction_patterns = [
        // Credit card numbers (13-19 digits)
        (Regex::new(r"\b(?:\d{4}[-\s]?){3,4}\b").unwrap(), "[REDACTED_CC]"),
        
        // API keys with common prefixes
        (Regex::new(r"(?i)(sk_|ghp_|Bearer\s+)[a-zA-Z0-9_\-]{10,}").unwrap(), "[REDACTED_API_KEY]"),

        // Email addresses  
        (Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b").unwrap(), "[REDACTED_EMAIL]"),
        
        // Phone numbers
        (Regex::new(r"\b(?:\+?48\s?)?(?:\d{3}[-\s]?){2}\d{3}\b").unwrap(), "[REDACTED_PHONE]"),

        // PESEL numbers (11 digits)
        (Regex::new(r"\b\d{11}\b").unwrap(), "[REDACTED_PESEL]"),
    ];

    for (pattern, replacement) in redaction_patterns.iter() {
        result = pattern.replace_all(&result, *replacement).to_string();
    }

    // Remove sensitive strings from excluded apps
    let excluded_set: HashSet<&str> = excluded_apps.iter().map(|s| s.as_str()).collect();
    
    if !excluded_set.is_empty() {
        // Simple check for app-specific patterns or known sensitive terms
        result = result.lines()
            .filter_map(|line| {
                if line.contains("password") || line.contains("secret") || line.contains("token") {
                    Some("[REDACTED_SENSITIVE_LINE]".to_string())
                } else {
                    Some(line.to_string())
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
    }

    result
}