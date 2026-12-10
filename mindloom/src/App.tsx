import React, { useState, useEffect } from 'react';
import FloatingPill from './components/FloatingPill';
import Dashboard from './components/Dashboard';

const App = () => {
  const [showDashboard, setShowDashboard] = useState(false);
  const [activeTab, setActiveTab] = useState('search');

  // Handle global keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      // Alt+Space for command palette 
      if (e.altKey && e.key === ' ') {
        e.preventDefault();
        setShowDashboard(!showDashboard);
        if (!showDashboard) setActiveTab('search');
      }
      
      // Tab to switch between modes
      if (showDashboard && e.key === 'Tab') {
        e.preventDefault();
        const tabs = ['search', 'ask', 'session'];
        const currentIndex = tabs.indexOf(activeTab);
        const nextIndex = (currentIndex + 1) % tabs.length;
        setActiveTab(tabs[nextIndex]);
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [showDashboard, activeTab]);

  if (!showDashboard) {
    return (
      <div className="min-h-screen bg-gray-900 flex items-center justify-center">
        <button 
          onClick={() => setShowDashboard(true)}
          className="bg-blue-600 hover:bg-blue-700 px-6 py-3 rounded-lg text-white"
        >
          Open MindLoom
        </button>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-900">
      {/* Command Palette Header */}
      <div className="bg-gray-800 border-b border-gray-700 p-4 flex justify-between items-center">
        <h1 className="text-xl font-bold">MindLoom</h1>
        <button 
          onClick={() => setShowDashboard(false)}
          className="text-gray-400 hover:text-white"
        >
          Close
        </button>
      </div>

      {/* Mode Tabs */}
      <div className="flex border-b border-gray-700">
        {[
          { id: 'search', label: 'Search & Timeline' },
          { id: 'ask', label: 'Ask MindLoom' }, 
          { id: 'session', label: 'Live Session' }
        ].map((tab) => (
          <button
            key={tab.id}
            onClick={() => setActiveTab(tab.id)}
            className={`px-4 py-2 text-sm font-medium ${
              activeTab === tab.id 
                ? 'text-blue-400 border-b-2 border-blue-400' 
                : 'text-gray-400 hover:text-white'
            }`}
          >
            {tab.label}
          </button>
        ))}
      </div>

      {/* Main Content Area */}
      <main className="p-6">
        {activeTab === 'search' && (
          <div>
            <h2 className="text-lg font-semibold mb-4">Search & Timeline</h2>
            <div className="bg-gray-800/50 rounded-lg p-4">
              <input 
                type="text" 
                placeholder="Search context, clipboard history..."
                className="w-full bg-gray-700 border border-gray-600 rounded px-3 py-2 text-white mb-4"
              />
              <div className="space-y-3">
                <div className="bg-gray-700/50 p-3 rounded">
                  <div className="flex justify-between items-start">
                    <h3 className="font-medium">Screen Capture</h3>
                    <span className="text-xs text-gray-400">Today, 09:30</span>
                  </div>
                  <p className="text-sm text-gray-300 mt-1">Project planning document with code example...</p>
                </div>
                <div className="bg-gray-700/50 p-3 rounded">
                  <div className="flex justify-between items-start">
                    <h3 className="font-medium">Clipboard Content</h3>
                    <span className="text-xs text-gray-400">Today, 09:25</span>
                  </div>
                  <p className="text-sm text-gray-300 mt-1">https://example.com/project-plan</p>
                </div>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'ask' && (
          <div>
            <h2 className="text-lg font-semibold mb-4">Ask MindLoom (RAG Chat)</h2>
            <div className="bg-gray-800/50 rounded-lg p-4">
              <div className="mb-4">
                <textarea 
                  placeholder="Ask anything about your context..."
                  rows={3}
                  className="w-full bg-gray-700 border border-gray-600 rounded px-3 py-2 text-white"
                />
                <button className="mt-2 bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded-md text-sm">
                  Ask
                </button>
              </div>
              
              <div className="space-y-4">
                <div className="bg-gray-700/50 p-3 rounded">
                  <p className="text-sm">Based on your context, here are some related notes and projects:</p>
                  <ul className="mt-2 text-sm list-disc pl-5 space-y-1">
                    <li>Project Planning - [[MindLoom/Projects/project_plan.md]]</li>
                    <li>Meeting Notes - [[MindLoom/Meta/meeting_notes.md]]</li>
                  </ul>
                </div>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'session' && (
          <div>
            <h2 className="text-lg font-semibold mb-4">Live Session & Quick Actions</h2>
            <div className="bg-gray-800/50 rounded-lg p-4">
              <div className="mb-4">
                <div className="flex items-center justify-between bg-gray-700/50 p-3 rounded mb-3">
                  <span className="text-sm">Current Session: Project Planning</span>
                  <span className="text-xs text-green-400">Active</span>
                </div>
                
                <div className="flex space-x-2">
                  <button 
                    onClick={() => console.log('Synthesizing session')}
                    className="bg-purple-600 hover:bg-purple-700 px-3 py-1 rounded text-sm"
                  >
                    Synthesize Session
                  </button>
                  <button 
                    onClick={() => console.log('Pause recording')}
                    className="bg-gray-600 hover:bg-gray-700 px-3 py-1 rounded text-sm"
                  >
                    Pause Recording
                  </button>
                </div>
              </div>
              
              <div className="space-y-2">
                <h3 className="font-medium">Recent Context</h3>
                <div className="bg-gray-700/50 p-3 rounded text-sm">
                  <p>• Screen capture: Project planning document with code example</p>
                  <p>• Clipboard: https://example.com/project-plan</p>
                </div>
              </div>
            </div>
          </div>
        )}
      </main>

      {/* Floating Pill Component */}
      <FloatingPill />
      
      {/* Dashboard Button in Footer */}
      <div className="fixed bottom-4 left-4">
        <button 
          onClick={() => setShowDashboard(true)}
          className="bg-gray-800 hover:bg-gray-700 px-3 py-2 rounded text-sm flex items-center"
        >
          <span>Memory Galaxy</span>
        </button>
      </div>

      {/* Memory Galaxy Dashboard Overlay */}
      {showDashboard && (
        <div className="fixed inset-0 bg-black/50 backdrop-blur-sm z-50">
          <div className="absolute top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 w-full max-w-6xl h-[80vh]">
            <Dashboard />
          </div>
        </div>
      )}
    </div>
  );
};

export default App;