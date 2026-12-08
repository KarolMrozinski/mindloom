import React, { useState, useEffect } from 'react';

const App = () => {
  const [isOpen, setIsOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [results, setResults] = useState<any[]>([]);
  const [activeIndex, setActiveIndex] = useState(0);

  // Simulate search functionality
  useEffect(() => {
    if (searchQuery.trim() === '') {
      setResults([]);
      return;
    }

    // Mock data for demonstration
    const mockResults = [
      { id: 1, title: 'Daily Notes', type: 'note', content: 'Review today\'s tasks and progress' },
      { id: 2, title: 'Task Management', type: 'task', content: 'Create new task from clipboard context' },
      { id: 3, title: 'Research Article', type: 'article', content: 'AI in productivity tools - latest research' },
    ];

    setResults(mockResults);
  }, [searchQuery]);

  // Handle global shortcut (Alt+Space)
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.altKey || e.metaKey) && e.key === ' ') {
        e.preventDefault();
        setIsOpen(!isOpen);
        
        if (!isOpen) {
          setTimeout(() => {
            const inputElement = document.getElementById('search-input');
            if (inputElement) {
              inputElement.focus();
            }
          }, 0);
        }
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isOpen]);

  // Handle keyboard navigation
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (!isOpen) return;
      
      switch (e.key) {
        case 'ArrowDown':
          e.preventDefault();
          setActiveIndex(prev => Math.min(prev + 1, results.length - 1));
          break;
        case 'ArrowUp':
          e.preventDefault();
          setActiveIndex(prev => Math.max(prev - 1, 0));
          break;
        case 'Enter':
          e.preventDefault();
          if (results.length > 0 && activeIndex < results.length) {
            // Handle selection
            console.log('Selected:', results[activeIndex]);
            setIsOpen(false);
          }
          break;
        case 'Escape':
          setIsOpen(false);
          break;
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isOpen, results, activeIndex]);

  const toggleWindow = () => {
    setIsOpen(!isOpen);
  };

  const clearSearch = () => {
    setSearchQuery('');
    setResults([]);
    setActiveIndex(0);
  };

  if (!isOpen) {
    return (
      <div className="flex items-center justify-center h-screen bg-gray-100">
        <button 
          onClick={toggleWindow}
          className="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600 transition"
        >
          Open MindLoom
        </button>
      </div>
    );
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center">
      {/* Backdrop */}
      <div 
        className="absolute inset-0 bg-black bg-opacity-30"
        onClick={toggleWindow}
      />
      
      {/* Dialog */}
      <div className="relative w-full max-w-2xl mx-4 bg-white rounded-lg shadow-xl overflow-hidden">
        {/* Search Bar */}
        <div className="p-4 border-b border-gray-200">
          <div className="flex items-center">
            <input
              id="search-input"
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search context, notes, tasks..."
              className="w-full px-4 py-3 text-lg border-none outline-none bg-gray-100 rounded focus:ring-2 focus:ring-blue-500"
            />
            <button 
              onClick={clearSearch}
              className="ml-2 p-2 text-gray-500 hover:text-gray-700"
            >
              ✕
            </button>
          </div>
        </div>

        {/* Results */}
        <div className="max-h-96 overflow-y-auto">
          {results.length === 0 ? (
            <div className="p-4 text-center text-gray-500">
              {searchQuery.trim() === '' 
                ? 'Start typing to search your context...' 
                : 'No results found'}
            </div>
          ) : (
            results.map((result, index) => (
              <div
                key={result.id}
                className={`p-4 border-b border-gray-100 cursor-pointer hover:bg-gray-50 ${
                  index === activeIndex ? 'bg-blue-50' : ''
                }`}
                onClick={() => {
                  console.log('Selected:', result);
                  setIsOpen(false);
                }}
              >
                <div className="flex justify-between items-start">
                  <div>
                    <h3 className="font-semibold text-gray-900">{result.title}</h3>
                    <p className="text-sm text-gray-600 mt-1">{result.content}</p>
                  </div>
                  <span className="px-2 py-1 bg-blue-100 text-blue-800 text-xs rounded">
                    {result.type}
                  </span>
                </div>
              </div>
            ))
          )}
        </div>

        {/* Footer */}
        <div className="p-3 bg-gray-50 text-sm text-gray-500 flex justify-between items-center">
          <div>Use ↑↓ to navigate, Enter to select</div>
          <button 
            onClick={toggleWindow}
            className="px-3 py-1 hover:bg-gray-200 rounded"
          >
            Close
          </button>
        </div>
      </div>
    </div>
  );
};

export default App;