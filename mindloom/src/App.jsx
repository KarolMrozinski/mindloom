// src/App.jsx

import React, { useState, useEffect } from 'react';
import './App.css';

function App() {
  const [isCommandPaletteOpen, setIsCommandPaletteOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [results, setResults] = useState([]);
  
  // Toggle command palette with Alt+Space (or Cmd+Shift+Space on Mac)
  useEffect(() => {
    const handleKeyDown = (e) => {
      if ((e.altKey || e.metaKey) && e.key === ' ') {
        e.preventDefault();
        setIsCommandPaletteOpen(!isCommandPaletteOpen);
      }
      
      // Close on Escape
      if (e.key === 'Escape') {
        setIsCommandPaletteOpen(false);
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isCommandPaletteOpen]);

  const handleSearch = (query) => {
    setSearchQuery(query);
    // Mock search results
    if (query.length > 0) {
      setResults([
        { id: 1, title: 'Send current context to Obsidian', type: 'action' },
        { id: 2, title: 'Generate daily summary now', type: 'action' },
        { id: 3, title: 'Pause recording (Private Mode)', type: 'action' },
      ]);
    } else {
      setResults([]);
    }
  };

  const executeAction = (action) => {
    // Mock action execution
    console.log(`Executing: ${action.title}`);
    setIsCommandPaletteOpen(false);
    setSearchQuery('');
    setResults([]);
  };

  return (
    <div className="min-h-screen bg-gray-50 flex items-center justify-center">
      {/* Command Palette */}
      {isCommandPaletteOpen && (
        <div className="fixed inset-0 bg-black bg-opacity-30 flex items-start justify-center pt-24 z-50">
          <div className="bg-white rounded-lg shadow-xl w-full max-w-md overflow-hidden">
            <div className="p-4 border-b border-gray-200">
              <input
                type="text"
                placeholder="Search or run command..."
                className="w-full p-3 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
                value={searchQuery}
                onChange={(e) => handleSearch(e.target.value)}
                autoFocus
              />
            </div>
            
            <div className="max-h-96 overflow-y-auto">
              {results.length > 0 ? (
                results.map((item) => (
                  <button
                    key={item.id}
                    className="w-full text-left p-4 hover:bg-gray-100 border-b border-gray-100"
                    onClick={() => executeAction(item)}
                  >
                    <div className="font-medium">{item.title}</div>
                  </button>
                ))
              ) : (
                <div className="p-4 text-center text-gray-500">
                  No results found
                </div>
              )}
            </div>
            
            <div className="p-3 bg-gray-50 text-xs text-gray-500 border-t border-gray-200">
              Press Esc to close, Enter to execute
            </div>
          </div>
        </div>
      )}

      {/* Main content */}
      <div className="text-center p-8 max-w-lg">
        <h1 className="text-3xl font-bold text-gray-800 mb-4">MindLoom</h1>
        <p className="text-gray-600 mb-6">
          Local-first context engine & Obsidian knowledge base connector
        </p>
        
        <div className="bg-white rounded-lg shadow-md p-6 mb-6">
          <h2 className="font-semibold text-lg mb-3">Features</h2>
          <ul className="text-left space-y-2 text-gray-700">
            <li>• Context capture with screen and clipboard monitoring</li>
            <li>• AI-powered knowledge extraction (LM Studio)</li>
            <li>• Automatic Obsidian integration</li>
            <li>• Privacy-preserving PII redaction</li>
            <li>• Command palette for quick actions</li>
          </ul>
        </div>

        <button
          onClick={() => setIsCommandPaletteOpen(true)}
          className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
        >
          Open Command Palette (Alt+Space)
        </button>
      </div>
    </div>
  );
}

export default App;