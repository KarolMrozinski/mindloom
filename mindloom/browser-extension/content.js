// browser-extension/content.js

// This script runs in the context of web pages to extract clean content

// Function to clean and extract main article content from a page
function extractCleanArticleContent() {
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

// Listen for messages from background script to extract content
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
    if (request.action === "extractPageContent") {
        const pageData = extractCleanArticleContent();
        sendResponse({ success: true, data: pageData });
        return true;
    } else if (request.action === "getSelectionText") {
        const selection = window.getSelection().toString();
        sendResponse({ success: true, text: selection });
        return true;
    }
});