import React, { useState } from 'react';

const Dashboard = () => {
  const [activeTab, setActiveTab] = useState<'swarm' | 'canvas' | 'p2p'>('swarm');

  return (
    <div className="min-h-screen bg-gray-50 dark:bg-gray-900 p-6">
      <div className="max-w-6xl mx-auto">
        <h1 className="text-3xl font-bold text-gray-900 dark:text-white mb-8">MindLoom Dashboard</h1>
        
        {/* Tab Navigation */}
        <div className="flex border-b border-gray-200 dark:border-gray-700 mb-6">
          <button
            onClick={() => setActiveTab('swarm')}
            className={`py-2 px-4 font-medium text-sm ${
              activeTab === 'swarm'
                ? 'border-b-2 border-blue-500 text-blue-600 dark:text-blue-400'
                : 'text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300'
            }`}
          >
            Multi-Agent Swarm
          </button>
          <button
            onClick={() => setActiveTab('canvas')}
            className={`py-2 px-4 font-medium text-sm ${
              activeTab === 'canvas'
                ? 'border-b-2 border-blue-500 text-blue-600 dark:text-blue-400'
                : 'text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300'
            }`}
          >
            Obsidian Canvas
          </button>
          <button
            onClick={() => setActiveTab('p2p')}
            className={`py-2 px-4 font-medium text-sm ${
              activeTab === 'p2p'
                ? 'border-b-2 border-blue-500 text-blue-600 dark:text-blue-400'
                : 'text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300'
            }`}
          >
            P2P Knowledge Drop
          </button>
        </div>

        {/* Multi-Agent Swarm Tab */}
        {activeTab === 'swarm' && (
          <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-6 mb-6">
            <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">Multi-Agent Research Swarm</h2>
            
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
              <div className="bg-blue-50 dark:bg-blue-900/30 rounded-lg p-4">
                <h3 className="font-medium text-blue-800 dark:text-blue-200">Retriever Agent</h3>
                <p className="text-sm text-blue-600 dark:text-blue-400 mt-1">Gathers relevant information from your knowledge base and Obsidian Vault</p>
              </div>
              
              <div className="bg-green-50 dark:bg-green-900/30 rounded-lg p-4">
                <h3 className="font-medium text-green-800 dark:text-green-200">Synthesizer Agent</h3>
                <p className="text-sm text-green-600 dark:text-green-400 mt-1">Analyzes and structures the collected information into coherent insights</p>
              </div>
              
              <div className="bg-purple-50 dark:bg-purple-900/30 rounded-lg p-4">
                <h3 className="font-medium text-purple-800 dark:text-purple-200">Publisher Agent</h3>
                <p className="text-sm text-purple-600 dark:text-purple-400 mt-1">Creates final reports with Mermaid diagrams and Obsidian links</p>
              </div>
            </div>
            
            <div className="flex items-center space-x-4">
              <input 
                type="text" 
                placeholder="Enter research topic..."
                className="flex-1 px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
              />
              <button className="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-md transition-colors">
                Start Research
              </button>
            </div>
          </div>
        )}

        {/* Obsidian Canvas Tab */}
        {activeTab === 'canvas' && (
          <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-6 mb-6">
            <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">Obsidian Visual Canvas</h2>
            
            <p className="text-gray-600 dark:text-gray-300 mb-4">
              Generate visual knowledge maps from your research topics.
            </p>
            
            <div className="flex items-center space-x-4">
              <input 
                type="text" 
                placeholder="Enter topic for canvas..."
                className="flex-1 px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
              />
              <button className="px-4 py-2 bg-purple-600 hover:bg-purple-700 text-white rounded-md transition-colors">
                Generate Canvas
              </button>
            </div>
          </div>
        )}

        {/* P2P Knowledge Drop Tab */}
        {activeTab === 'p2p' && (
          <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-6 mb-6">
            <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">P2P Knowledge Drop</h2>
            
            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              <div>
                <h3 className="font-medium text-gray-900 dark:text-white mb-3">Send Knowledge Package</h3>
                
                <div className="space-y-4">
                  <input 
                    type="text" 
                    placeholder="Host IP (e.g. 192.168.1.100)"
                    className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                  />
                  
                  <input 
                    type="number" 
                    placeholder="Port (e.g. 47291)"
                    className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                  />
                  
                  <input 
                    type="text" 
                    placeholder="PIN Code (6 digits)"
                    className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                  />
                  
                  <input 
                    type="text" 
                    placeholder="Package Title"
                    className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                  />
                  
                  <textarea 
                    placeholder="Description (optional)"
                    rows={2}
                    className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                  ></textarea>
                  
                  <button className="w-full px-4 py-2 bg-green-600 hover:bg-green-700 text-white rounded-md transition-colors">
                    Send Package
                  </button>
                </div>
              </div>
              
              <div>
                <h3 className="font-medium text-gray-900 dark:text-white mb-3">Receive Knowledge Package</h3>
                
                <div className="space-y-4">
                  <div className="bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-800 rounded-lg p-4">
                    <p className="text-sm text-yellow-700 dark:text-yellow-300 mb-2">To receive knowledge packages:</p>
                    <ol className="list-decimal list-inside text-sm text-yellow-600 dark:text-yellow-400 space-y-1">
                      <li>Generate a PIN code</li>
                      <li>Share your IP and PIN with others</li>
                      <li>Receive packages sent to this device</li>
                    </ol>
                  </div>
                  
                  <button className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-md transition-colors">
                    Generate PIN
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};

export default Dashboard;