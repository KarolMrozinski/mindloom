// browser-extension/popup.js

document.addEventListener('DOMContentLoaded', async function() {
    const portInput = document.getElementById('port');
    const tokenInput = document.getElementById('token'); 
    const saveBtn = document.getElementById('saveBtn');
    const statusDiv = document.getElementById('status');
    
    // Load saved settings
    try {
        const result = await chrome.storage.local.get(['mindloomPort', 'mindloomToken']);
        if (result.mindloomPort) {
            portInput.value = result.mindloomPort;
        }
        if (result.mindloomToken) {
            tokenInput.value = result.mindloomToken;
        }
    } catch (error) {
        console.error('Error loading settings:', error);
    }
    
    // Save button handler
    saveBtn.addEventListener('click', async function() {
        const port = parseInt(portInput.value);
        const token = tokenInput.value.trim();
        
        if (!port || port < 1024 || port > 65535) {
            showStatus('Please enter a valid port number (1024-65535)', 'error');
            return;
        }
        
        if (!token) {
            showStatus('Please enter an API token', 'error'); 
            return;
        }
        
        try {
            await chrome.runtime.sendMessage({
                action: "updateSettings",
                port: port,
                token: token
            });
            
            showStatus('Settings saved successfully!', 'success');
        } catch (error) {
            console.error('Error saving settings:', error);
            showStatus('Failed to save settings', 'error');
        }
    });
    
    function showStatus(message, type) {
        statusDiv.textContent = message;
        statusDiv.className = `status ${type}`;
        statusDiv.style.display = 'block';
        
        setTimeout(() => {
            statusDiv.style.display = 'none';
        }, 3000);
    }
});