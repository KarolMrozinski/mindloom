// browser-extension/background.js

// Default settings
const DEFAULT_PORT = 47291;
const DEFAULT_TOKEN = "mindloom-api-token-12345";

// Initialize storage with default values if not set
chrome.runtime.onStartup.addListener(async () => {
    try {
        const result = await chrome.storage.local.get(['mindloomPort', 'mindloomToken']);
        
        if (!result.mindloomPort) {
            await chrome.storage.local.set({ mindloomPort: DEFAULT_PORT });
        }
        
        if (!result.mindloomToken) {
            await chrome.storage.local.set({ mindloomToken: DEFAULT_TOKEN });
        }
    } catch (error) {
        console.error('Error initializing storage:', error);
    }
});

// Create context menu items
chrome.runtime.onInstalled.addListener(() => {
    // Create main menu item
    chrome.contextMenus.create({
        id: "mindloom-main",
        title: "MindLoom Companion",
        contexts: ["page"]
    });
    
    // Create submenu items
    chrome.contextMenus.create({
        id: "mindloom-weave-page",
        parentId: "mindloom-main", 
        title: "Weave Page to Obsidian (MindLoom)",
        contexts: ["page"]
    });
    
    chrome.contextMenus.create({
        id: "mindloom-save-selection",
        parentId: "mindloom-main",
        title: "Save Selection to MindLoom",
        contexts: ["selection"] 
    });
});

// Handle context menu clicks
chrome.contextMenus.onClicked.addListener(async (info, tab) => {
    if (!tab || !tab.url) return;
    
    try {
        const settings = await chrome.storage.local.get(['mindloomPort', 'mindloomToken']);
        
        if (info.menuItemId === "mindloom-weave-page") {
            // Get the current page content
            const result = await chrome.scripting.executeScript({
                target: { tabId: tab.id },
                func: extractPageContent,
            });
            
            if (result && result[0] && result[0].result) {
                const pageData = result[0].result;
                
                // Send to MindLoom bridge
                await sendToMindLoomBridge({
                    url: tab.url,
                    title: tab.title || "Untitled Page",
                    content: pageData.content,
                    selection: null,
                    action: "synthesize_to_obsidian"
                }, settings.mindloomPort, settings.mindloomToken);
            }
        } else if (info.menuItemId === "mindloom-save-selection") {
            // Get the selected text
            const result = await chrome.scripting.executeScript({
                target: { tabId: tab.id },
                func: () => window.getSelection().toString()
            });
            
            if (result && result[0] && result[0].result) {
                const selectionText = result[0].result;
                
                // Send selected text to MindLoom bridge
                await sendToMindLoomBridge({
                    url: tab.url,
                    title: tab.title || "Untitled Page",
                    content: "",
                    selection: selectionText,
                    action: "index"
                }, settings.mindloomPort, settings.mindloomToken);
            }
        }
    } catch (error) {
        console.error('Error processing context menu item:', error);
        
        // Show notification to user
        chrome.notifications.create({
            type: 'basic',
            iconUrl: 'icon128.png',
            title: 'MindLoom Error',
            message: `Failed to process page content: ${error.message || 'Unknown error'}`
        });
    }
});

// Function to extract clean article content from a page
function extractPageContent() {
    // Remove common elements that aren't part of the main article content
    const removeSelectors = [
        'header', 
        'footer',
        'nav', 
        '.advertisement',
        '.ad',
        '.sidebar',
        '.widget',
        '[class*="ad"]',
        '[id*="ad"]'
    ];
    
    // Clone document to avoid modifying original
    const clonedDoc = document.cloneNode(true);
    
    // Remove unwanted elements
    removeSelectors.forEach(selector => {
        const elementsToRemove = clonedDoc.querySelectorAll(selector);
        elementsToRemove.forEach(el => el.remove());
    });
    
    // Try different methods to find main content
    let contentElement = null;
    
    // Look for common article/content containers
    const possibleContentSelectors = [
        'article',
        '[role="main"]', 
        '.content',
        '.post-content',
        '.entry-content',
        '.article-body'
    ];
    
    for (const selector of possibleContentSelectors) {
        contentElement = clonedDoc.querySelector(selector);
        if (contentElement) break;
    }
    
    // If no specific content element found, use body
    if (!contentElement) {
        contentElement = clonedDoc.body;
    }
    
    // Get text content and clean it up
    let cleanedContent = contentElement.textContent || '';
    
    // Remove extra whitespace and normalize
    cleanedContent = cleanedContent.trim().replace(/\s+/g, ' ');
    
    return {
        title: document.title,
        url: window.location.href,
        content: cleanedContent
    };
}

// Function to send data to MindLoom bridge
async function sendToMindLoomBridge(data, port, token) {
    try {
        const response = await fetch(`http://127.0.0.1:${port}/api/v1/ingest`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${token}`
            },
            body: JSON.stringify(data)
        });
        
        const result = await response.json();
        
        if (response.ok) {
            // Show success notification
            chrome.notifications.create({
                type: 'basic',
                iconUrl: 'icon128.png', 
                title: 'MindLoom Success',
                message: `Successfully processed content in MindLoom`
            });
        } else {
            throw new Error(result.message || 'Failed to process content');
        }
    } catch (error) {
        console.error('Error sending to MindLoom bridge:', error);
        
        // Show failure notification
        chrome.notifications.create({
            type: 'basic',
            iconUrl: 'icon128.png',
            title: 'MindLoom Error', 
            message: `Failed to send content: ${error.message || 'Unknown error'}`
        });
    }
}

// Handle messages from popup
chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
    if (message.action === "updateSettings") {
        chrome.storage.local.set({
            mindloomPort: message.port,
            mindloomToken: message.token
        }).then(() => {
            sendResponse({ success: true });
        });
        
        return true; // Keep message channel open for async response
    }
});