import React, { useState, useEffect } from 'react';

const App = () => {
  const [searchQuery, setSearchQuery] = useState('');
  const [results, setResults] = useState([]);
  const [isFocused, setIsFocused] = useState(false);

  // Mock data for demonstration
  const mockResults = [
    { id: 1, title: 'Project Documentation', type: 'Documentation', content: 'API specification and usage guidelines...' },
    { id: 2, title: 'Meeting Notes - Q4 Planning', type: 'Task', content: 'Discussed roadmap for next quarter...' },
    { id: 3, title: 'Research on Rust Performance', type: 'Article/Research', content: 'Analysis of memory usage patterns in async applications...' },
  ];

  useEffect(() => {
    if (searchQuery.trim() === '') {
      setResults([]);
    } else {
      // Simulate search
      const filtered = mockResults.filter(item =>
        item.title.toLowerCase().includes(searchQuery.toLowerCase()) ||
        item.content.toLowerCase().includes(searchQuery.toLowerCase())
      );
      setResults(filtered);
    }
  }, [searchQuery]);

  const handleCommand = (command) => {
    console.log('Executing command:', command);
    // In a real app, this would trigger actual actions
    setSearchQuery('');
  };

  return (
    <div className="min-h-screen bg-gray-50 flex items-center justify-center p-4">
      <div className="w-full max-w-2xl">
        {/* Command Palette Header */}
        <div className="text-center mb-8">
          <h1 className="text-3xl font-bold text-gray-900 mb-2">MindLoom</h1>
          <p className="text-gray-600">Context Capture & Knowledge Engine</p>
        </div>

        {/* Search Input */}
        <div className="relative mb-6">
          <input
            type="text"
            placeholder="Search context, notes or commands..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            onFocus={() => setIsFocused(true)}
            onBlur={() => setTimeout(() => setIsFocused(false), 200)}
            className="w-full px-4 py-3 bg-white border border-gray-300 rounded-lg shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent text-lg"
          />
          
          {/* Search icon */}
          <div className="absolute right-3 top-3">
            <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-10a8 8 0 11-16 0 8 8 0 0116 0z" />
            </svg>
          </div>
        </div>

        {/* Action Buttons */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
          <button 
            onClick={() => handleCommand('send_context')}
            className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors flex items-center justify-center"
          >
            <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
            </svg>
            Send Context
          </button>
          
          <button 
            onClick={() => handleCommand('daily_summary')}
            className="px-4 py-2 bg-green-600 text-white rounded-lg hover:bg-green-700 transition-colors flex items-center justify-center"
          >
            <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
            Daily Summary
          </button>
          
          <button 
            onClick={() => handleCommand('toggle_private')}
            className="px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 transition-colors flex items-center justify-center"
          >
            <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M2.458 12C3.732 7.943 8.07 5 12 5c1.512 0 2.989.388 4.262 1.076l.415-.415a2.006 2.006 0 012.454 2.454l-.415.415c.688 1.273 1.076 2.75 1.076 4.262 0 3.991-2.942 8.33-7 9.609-1.272-.688-2.75-1.076-4.262-1.076-3.991-1.272-6.933-5.611-7.997-10.292L2.458 12z" />
            </svg>
            Private Mode
          </button>
        </div>

        {/* Results List */}
        {searchQuery && (
          <div className="bg-white rounded-lg shadow-md overflow-hidden">
            <ul className="divide-y divide-gray-200">
              {results.length > 0 ? (
                results.map((item) => (
                  <li key={item.id} className="p-4 hover:bg-gray-50 cursor-pointer">
                    <div className="flex items-start">
                      <div className={`w-3 h-3 rounded-full mt-1.5 mr-3 ${
                        item.type === 'Documentation' ? 'bg-blue-500' :
                        item.type === 'Task' ? 'bg-green-500' :
                        'bg-purple-500'
                      }`}></div>
                      <div className="flex-1">
                        <h3 className="font-medium text-gray-900">{item.title}</h3>
                        <p className="text-sm text-gray-600 mt-1">{item.content}</p>
                        <span className="inline-block px-2 py-1 text-xs font-semibold text-blue-800 bg-blue-100 rounded-full mt-2">
                          {item.type}
                        </span>
                      </div>
                    </div>
                  </li>
                ))
              ) : (
                <li className="p-4 text-center text-gray-500">
                  No results found
                </li>
              )}
            </ul>
          </div>
        )}

        {/* Quick Actions */}
        <div className="mt-8 bg-white rounded-lg shadow-md p-6">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">Quick Actions</h2>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <button 
              onClick={() => handleCommand('new_note')}
              className="flex items-center p-3 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors"
            >
              <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5 text-blue-600 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
              </svg>
              New Note
            </button>
            
            <button 
              onClick={() => handleCommand('open_settings')}
              className="flex items-center p-3 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors"
            >
              <svg xmlns="http://www.w3.org/2000/svg" className="h-5 w-5 text-blue-600 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.038 1.639-1.639 2.675-1.257 1.038.426 1.639 1.639 1.257 2.675-.426 1.038-1.639 1.639-2.675 1.257-1.038-.426-1.639-1.639-1.257-2.675zM14 12a2 2 0 10-4 0 2 2 0 004 0z" />
              </svg>
              Settings
            </button>
          </div>
        </div>

        {/* Status Bar */}
        <div className="mt-8 text-center text-sm text-gray-500">
          <p>Context Capture Active • Obsidian Sync: Connected</p>
        </div>
      </div>
    </div>
  );
};

export default App;