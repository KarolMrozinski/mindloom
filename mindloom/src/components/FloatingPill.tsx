import React, { useState, useEffect } from 'react';

const FloatingPill = () => {
  const [isVisible, setIsVisible] = useState(true);
  const [suggestion, setSuggestion] = useState<string | null>(null);
  const [quickActions, setQuickActions] = useState<string[]>([]);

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

  if (!isVisible) return null;

  return (
    <div className="fixed bottom-4 right-4 z-50">
      {/* Pill Container */}
      <div className="bg-gray-800/90 backdrop-blur-sm rounded-full px-4 py-2 flex items-center space-x-3 shadow-lg border border-gray-700">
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
    </div>
  );
};

export default FloatingPill;