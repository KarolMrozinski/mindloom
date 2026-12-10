import React, { useState, useEffect, useRef } from 'react';

const FloatingPill = () => {
  const [isVisible, setIsVisible] = useState(true);
  const [suggestion, setSuggestion] = useState<string | null>(null);
  const [quickActions, setQuickActions] = useState<string[]>([]);
  const [isDragging, setIsDragging] = useState(false);
  const [showNotification, setShowNotification] = useState<{message: string, type: 'success' | 'info'} | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  // Simulate getting context-aware suggestions
  useEffect(() => {
    // In a real implementation, this would:
    // 1. Listen to Tauri events for new context 
    // 2. Get suggestions from ambient engine
    // 3. Show relevant quick actions
    
    const timer = setTimeout(() => {
      setSuggestion("Found related note: [[Project Planning]]");
      setQuickActions([
        "Send to Obsidian",
        "Explain with LLM", 
        "Extract tasks"
      ]);
    }, 2000);

    return () => clearTimeout(timer);
  }, []);

  const handleAction = (action: string) => {
    // In a real implementation, this would:
    // 1. Call Tauri commands
    // 2. Execute the action in backend
    
    console.log(`Executing action: ${action}`);
    
    // Reset after execution
    setSuggestion(null);
    setQuickActions([]);
  };

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  };

  const handleDragLeave = () => {
    setIsDragging(false);
  };

  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
    
    if (e.dataTransfer.files.length > 0) {
      // Show notification
      setShowNotification({message: "Processing file...", type: 'info'});
      
      try {
        // Simulate processing - in real app this would call Tauri command
        await new Promise(resolve => setTimeout(resolve, 1500));
        
        // In a real implementation, we'd:
        // const file = e.dataTransfer.files[0];
        // await window.tauri.invoke('process_file_drop', { filePath: file.path });
        setShowNotification({message: "File processed successfully", type: 'success'});
      } catch (error) {
        console.error("Error processing dropped file:", error);
        setShowNotification({message: "Failed to process file", type: 'info'});
      }
      
      // Hide notification after delay
      setTimeout(() => setShowNotification(null), 3000);
    }
  };

  const handleFileSelect = () => {
    if (fileInputRef.current) {
      fileInputRef.current.click();
    }
  };

  const handleFileInputChange = async (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files.length > 0) {
      // Show notification
      setShowNotification({message: "Processing file...", type: 'info'});
      
      try {
        // Simulate processing - in real app this would call Tauri command
        await new Promise(resolve => setTimeout(resolve, 1500));
        
        // In a real implementation, we'd:
        // const file = e.target.files[0];
        // await window.tauri.invoke('process_file_drop', { filePath: file.path });
        setShowNotification({message: "File processed successfully", type: 'success'});
      } catch (error) {
        console.error("Error processing selected file:", error);
        setShowNotification({message: "Failed to process file", type: 'info'});
      }
      
      // Hide notification after delay
      setTimeout(() => setShowNotification(null), 3000);
    }
  };

  if (!isVisible) return null;

  return (
    <div 
      className="fixed bottom-4 right-4 z-50"
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      {/* Hidden file input */}
      <input
        type="file"
        ref={fileInputRef}
        onChange={handleFileInputChange}
        className="hidden"
        accept=".pdf,.md,.txt,.csv,.json,.rs,.ts,.py,.go,.js"
      />
      
      {/* Pill Container */}
      <div 
        className={`bg-gray-800/90 backdrop-blur-sm rounded-full px-4 py-2 flex items-center space-x-3 shadow-lg border ${
          isDragging ? 'border-blue-500 bg-blue-900/30' : 'border-gray-700'
        } transition-all duration-200`}
      >
        {/* Pill Icon */}
        <div className="w-2 h-2 bg-blue-400 rounded-full animate-pulse"></div>
        
        {/* Suggestion Text */}
        {suggestion && (
          <span className="text-white text-sm font-medium">
            {suggestion}
          </span>
        )}
        
        {/* Quick Actions Dropdown */}
        {quickActions.length > 0 && (
          <div className="relative">
            <button 
              onClick={() => setQuickActions([])}
              className="text-blue-300 hover:text-white text-sm font-medium"
            >
              Actions ▼
            </button>
            <div className="absolute bottom-full right-0 mb-2 bg-gray-900 rounded-lg shadow-xl border border-gray-700 min-w-max">
              {quickActions.map((action, index) => (
                <button
                  key={index}
                  onClick={() => handleAction(action)}
                  className="block w-full text-left px-4 py-2 text-sm text-gray-200 hover:bg-gray-800 transition-colors"
                >
                  {action}
                </button>
              ))}
            </div>
          </div>
        )}
        
        {/* File Drop Indicator */}
        <button 
          onClick={handleFileSelect}
          className="text-gray-400 hover:text-white text-xs flex items-center"
          title="Drop a file here to process or click to select files"
        >
          <svg xmlns="http://www.w3.org/2000/svg" className="h-4 w-4 mr-1" viewBox="0 0 20 20" fill="currentColor">
            <path fillRule="evenodd" d="M3 17a1 1 0 011-1v-2.586l.293.293A4 4 0 007.293 13H8a1 1 0 010 2H7.293a3 3 0 00-2.121.879L3 17zm4.586-3H9a1 1 0 010 2h-.414l-1.707 1.707A4 4 0 0013.707 13H15a1 1 0 010 2h-1.293a3 3 0 00-2.121.879L13 17a1 1 0 01-1.414.707L6.586 14zM18 3a1 1 0 01-1 1H4a1 1 0 01-1-1V1a1 1 0 011-1h12a1 1 0 011 1v1z" clipRule="evenodd" />
          </svg>
          Drop File
        </button>

        {/* Close Button */}
        <button 
          onClick={() => setIsVisible(false)}
          className="text-gray-400 hover:text-white text-xs"
        >
          ×
        </button>
      </div>
      
      {/* Tooltip for more info */}
      {suggestion && (
        <div className="absolute bottom-full left-1/2 transform -translate-x-1/2 mb-2 bg-gray-900 rounded-lg px-3 py-2 shadow-xl border border-gray-700 text-xs text-gray-300">
          Context-aware suggestion
        </div>
      )}
      
      {/* Notification */}
      {showNotification && (
        <div className={`absolute bottom-full left-1/2 transform -translate-x-1/2 mb-2 px-4 py-2 rounded-lg shadow-xl border ${
          showNotification.type === 'success' 
            ? 'bg-green-900/90 border-green-700 text-green-200' 
            : 'bg-blue-900/90 border-blue-700 text-blue-200'
        }`}>
          {showNotification.message}
        </div>
      )}
    </div>
  );
};

export default FloatingPill;