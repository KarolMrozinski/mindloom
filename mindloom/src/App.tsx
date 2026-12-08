import React, { useState, useEffect } from 'react';
import './App.css';

// Define types for our data structures
interface ContextItem {
  id: string;
  title: string;
  content: string;
  type: string;
  timestamp: number;
}

function App() {
  const [isPaletteOpen, setIsPaletteOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [filteredItems, setFilteredItems] = useState<ContextItem[]>([]);
  const [activeIndex, setActiveIndex] = useState(0);

  // Mock data for demonstration
  useEffect(() => {
    const mockData: ContextItem[] = [
      { id: '1', title: 'Project Discussion', content: 'Discussed new architecture with team...', type: 'meeting', timestamp: Date.now() - 3600000 },
      { id: '2', title: 'Research Notes', content: 'Found interesting patterns in data analysis...', type: 'research', timestamp: Date.now() - 7200000 },
      { id: '3', title: 'Task Assignment', content: 'Complete the dashboard redesign by Friday...', type: 'task', timestamp: Date.now() - 10800000 }
    ];
    
    setFilteredItems(mockData);
  }, []);

  // Handle global shortcut (Alt+Space)
  useEffect(() => {
    const handleGlobalShortcut = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === ' ') {
        setIsPaletteOpen(true);
        e.preventDefault();
      }
      
      if (isPaletteOpen && e.key === 'Escape') {
        setIsPaletteOpen(false);
      }
    };

    window.addEventListener('keydown', handleGlobalShortcut);
    return () => window.removeEventListener('keydown', handleGlobalShortcut);
  }, [isPaletteOpen]);

  // Handle keyboard navigation
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (!isPaletteOpen) return;
      
      if (e.key === 'ArrowDown') {
        setActiveIndex(prev => Math.min(prev + 1, filteredItems.length - 1));
        e.preventDefault();
      }
      
      if (e.key === 'ArrowUp') {
        setActiveIndex(prev => Math.max(prev - 1, 0));
        e.preventDefault();
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isPaletteOpen, filteredItems.length]);

  const togglePalette = () => {
    setIsPaletteOpen(!isPaletteOpen);
    if (!isPaletteOpen) {
      setSearchQuery('');
    }
  };

  const searchItems = (query: string) => {
    // In a real implementation, this would search through database and vectors
    if (!query.trim()) {
      setFilteredItems([]);
      return;
    }
    
    // Mock filtering - in reality, it would use FTS5 + vector search
    const results = [
      { id: '1', title: 'Project Discussion', content: 'Discussed new architecture with team...', type: 'meeting', timestamp: Date.now() - 3600000 },
      { id: '2', title: 'Research Notes', content: 'Found interesting patterns in data analysis...', type: 'research', timestamp: Date.now() - 7200000 }
    ];
    
    setFilteredItems(results);
  };

  useEffect(() => {
    searchItems(searchQuery);
  }, [searchQuery]);

  const executeAction = (action: string) => {
    // In a real implementation, this would call Tauri backend functions
    console.log(`Executing action: ${action}`);
    setIsPaletteOpen(false);
    setSearchQuery('');
  };

  return (
    <div className="app-container">
      {/* System Tray Icon - This would be handled by Tauri */}
      <button 
        onClick={togglePalette}
        className="tray-button"
        aria-label="Open MindLoom Command Palette"
      >
        🧠
      </button>
      
      {/* Command Palette Modal */}
      {isPaletteOpen && (
        <div className="palette-overlay" onClick={() => setIsPaletteOpen(false)}>
          <div 
            className="palette-content" 
            onClick={(e) => e.stopPropagation()}
          >
            <div className="search-container">
              <input
                type="text"
                placeholder="Search or type a command..."
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                autoFocus
                className="search-input"
              />
              <span className="search-icon">🔍</span>
            </div>
            
            {filteredItems.length > 0 ? (
              <div className="results-container">
                {filteredItems.map((item, index) => (
                  <div 
                    key={item.id}
                    className={`result-item ${index === activeIndex ? 'active' : ''}`}
                    onClick={() => executeAction(`view_${item.type}`)}
                  >
                    <div className="result-icon">{item.type === 'task' ? '📝' : item.type === 'research' ? '🔬' : '💬'}</div>
                    <div className="result-content">
                      <h3>{item.title}</h3>
                      <p>{item.content}</p>
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="no-results">No results found</div>
            )}
            
            <div className="actions-container">
              <button 
                onClick={() => executeAction('send_to_obsidian')}
                className="action-button"
              >
                📝 Send to Obsidian
              </button>
              <button 
                onClick={() => executeAction('daily_summary')}
                className="action-button"
              >
                📅 Daily Summary Now
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;