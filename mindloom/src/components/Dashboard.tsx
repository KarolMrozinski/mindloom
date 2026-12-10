import React, { useState } from 'react';

const Dashboard = () => {
  const [activeTab, setActiveTab] = useState('knowledge-graph');
  
  // Mock data for the dashboard
  const mockGraphData = [
    { id: 1, name: "Project Planning", type: "note", connections: 3 },
    { id: 2, name: "Meeting Notes", type: "session", connections: 2 },
    { id: 3, name: "Research Findings", type: "research", connections: 4 },
    { id: 4, name: "Code Snippet", type: "code", connections: 1 },
  ];

  const mockAnalyticsData = {
    totalNotes: 42,
    activeSessions: 3,
    activityTime: '8h 24m',
    recentActivity: [
      { time: '09:30', action: 'Created new note' },
      { time: '10:15', action: 'Added to daily note' },
      { time: '11:45', action: 'Session summary generated' },
    ]
  };

  const mockMeetingData = [
    { id: 1, title: "Quarterly Planning", date: "2026-12-09", duration: "1h 30m" },
    { id: 2, title: "Team Sync", date: "2026-12-08", duration: "45m" },
  ];

  const mockPlugins = [
    { id: 'plugin-1', name: 'PDF Ingestor', version: '1.0.0', permissions: ['read_context', 'write_obsidian'] },
    { id: 'plugin-2', name: 'Code Analyzer', version: '2.1.3', permissions: ['read_context'] },
  ];

  const mockBackupInfo = {
    lastBackup: '2026-12-09',
    backupSize: '45MB'
  };

  const mockDreamingAgentStatus = {
    lastRun: '2026-12-09 08:00',
    nextRun: '2026-12-10 08:00',
    activeSessions: 3,
    newNotes: 5
  };

  return (
    <div className="min-h-screen bg-gray-900 text-white p-6">
      <div className="max-w-7xl mx-auto">
        <h1 className="text-3xl font-bold mb-8">Memory Galaxy Dashboard</h1>
        
        {/* Tab Navigation */}
        <div className="flex space-x-4 border-b border-gray-700 mb-8">
          {[
            { id: 'knowledge-graph', label: 'Interactive Knowledge Graph' },
            { id: 'analytics', label: 'Deep Work Analytics' },
            { id: 'meetings', label: 'Meeting Scribe & Audio' },
            { id: 'system', label: 'System & Agents' }
          ].map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`pb-2 px-4 font-medium ${
                activeTab === tab.id 
                  ? 'text-blue-400 border-b-2 border-blue-400' 
                  : 'text-gray-400 hover:text-white'
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>

        {/* Tab Content */}
        <div className="bg-gray-800/50 rounded-xl p-6">
          {activeTab === 'knowledge-graph' && (
            <div>
              <h2 className="text-xl font-semibold mb-4">Interactive Knowledge Graph</h2>
              <p className="text-gray-400 mb-4">Visual representation of your knowledge connections</p>
              
              {/* Mock Graph Visualization */}
              <div className="relative h-96 bg-gray-900 rounded-lg border border-gray-700 flex items-center justify-center">
                <div className="grid grid-cols-2 gap-8 text-center">
                  {mockGraphData.map((node) => (
                    <div key={node.id} className="bg-gray-800 p-4 rounded-lg border border-gray-600 hover:border-blue-500 transition-colors">
                      <div className={`w-8 h-8 mx-auto mb-2 rounded-full flex items-center justify-center ${
                        node.type === 'note' ? 'bg-blue-500/20 text-blue-400' :
                        node.type === 'session' ? 'bg-purple-500/20 text-purple-400' :
                        node.type === 'research' ? 'bg-green-500/20 text-green-400' : 
                        'bg-yellow-500/20 text-yellow-400'
                      }`}>
                        {node.type.charAt(0).toUpperCase()}
                      </div>
                      <h3 className="font-medium">{node.name}</h3>
                      <p className="text-sm text-gray-400 mt-1">{node.connections} connections</p>
                    </div>
                  ))}
                </div>
                
                {/* Mock Connections */}
                <svg className="absolute inset-0 w-full h-full pointer-events-none" style={{ zIndex: -1 }}>
                  <line x1="25%" y1="30%" x2="75%" y2="20%" stroke="#4B5563" strokeWidth="1" />
                  <line x1="25%" y1="30%" x2="25%" y2="70%" stroke="#4B5563" strokeWidth="1" />
                  <line x1="75%" y1="20%" x2="75%" y2="70%" stroke="#4B5563" strokeWidth="1" />
                </svg>
              </div>
            </div>
          )}

          {activeTab === 'analytics' && (
            <div>
              <h2 className="text-xl font-semibold mb-4">Deep Work Analytics</h2>
              <p className="text-gray-400 mb-6">Your productivity insights and activity statistics</p>
              
              {/* Stats Grid */}
              <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
                <div className="bg-gray-700/50 p-4 rounded-lg">
                  <h3 className="text-sm text-gray-400">Total Notes</h3>
                  <p className="text-2xl font-bold">{mockAnalyticsData.totalNotes}</p>
                </div>
                <div className="bg-gray-700/50 p-4 rounded-lg">
                  <h3 className="text-sm text-gray-400">Active Sessions</h3>
                  <p className="text-2xl font-bold">{mockAnalyticsData.activeSessions}</p>
                </div>
                <div className="bg-gray-700/50 p-4 rounded-lg">
                  <h3 className="text-sm text-gray-400">Activity Time</h3>
                  <p className="text-2xl font-bold">{mockAnalyticsData.activityTime}</p>
                </div>
              </div>
              
              {/* Recent Activity */}
              <div className="bg-gray-700/50 p-4 rounded-lg">
                <h3 className="font-medium mb-3">Recent Activity</h3>
                <ul className="space-y-2">
                  {mockAnalyticsData.recentActivity.map((activity, index) => (
                    <li key={index} className="flex justify-between text-sm py-1 border-b border-gray-600 last:border-0">
                      <span className="text-gray-400">{activity.time}</span>
                      <span>{activity.action}</span>
                    </li>
                  ))}
                </ul>
              </div>
            </div>
          )}

          {activeTab === 'meetings' && (
            <div>
              <h2 className="text-xl font-semibold mb-4">Meeting Scribe & Audio</h2>
              <p className="text-gray-400 mb-6">Record and transcribe your meetings automatically</p>
              
              {/* Meeting List */}
              <div className="space-y-4">
                {mockMeetingData.map((meeting) => (
                  <div key={meeting.id} className="bg-gray-700/50 p-4 rounded-lg flex justify-between items-center">
                    <div>
                      <h3 className="font-medium">{meeting.title}</h3>
                      <p className="text-sm text-gray-400">{meeting.date} • {meeting.duration}</p>
                    </div>
                    <button 
                      onClick={() => console.log(`Transcribing ${meeting.title}`)}
                      className="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded-md text-sm"
                    >
                      Transcribe
                    </button>
                  </div>
                ))}
              </div>
              
              {/* Recording Controls */}
              <div className="mt-8 bg-gray-700/50 p-4 rounded-lg">
                <h3 className="font-medium mb-3">Start New Meeting</h3>
                <div className="flex items-center space-x-4">
                  <input 
                    type="text" 
                    placeholder="Meeting title"
                    className="bg-gray-600 border border-gray-500 rounded px-3 py-2 text-sm flex-1"
                  />
                  <button 
                    onClick={() => console.log('Starting meeting recording')}
                    className="bg-red-600 hover:bg-red-700 px-4 py-2 rounded-md text-sm flex items-center"
                  >
                    <span className="w-2 h-2 bg-white rounded-full mr-2"></span>
                    Record
                  </button>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'system' && (
            <div>
              <h2 className="text-xl font-semibold mb-4">System & Agents</h2>
              
              {/* Nightly Dreaming Agent */}
              <div className="bg-gray-700/50 rounded-lg p-6 mb-8">
                <h3 className="font-medium text-lg mb-4 flex items-center">
                  <span className="w-3 h-3 bg-purple-500 rounded-full mr-2"></span>
                  Nightly Dreaming Agent
                </h3>
                
                <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                  <div>
                    <p className="text-gray-400 mb-4">Status</p>
                    <div className="space-y-3">
                      <div className="flex justify-between">
                        <span>Last run:</span> 
                        <span>{mockDreamingAgentStatus.lastRun}</span>
                      </div>
                      <div className="flex justify-between">
                        <span>Next run:</span>
                        <span>{mockDreamingAgentStatus.nextRun}</span>
                      </div>
                      <div className="flex justify-between">
                        <span>Active sessions:</span>
                        <span>{mockDreamingAgentStatus.activeSessions}</span>
                      </div>
                      <div className="flex justify-between">
                        <span>New notes generated:</span>
                        <span>{mockDreamingAgentStatus.newNotes}</span>
                      </div>
                    </div>
                  </div>
                  
                  <div className="bg-gray-800/50 p-4 rounded-lg flex items-center">
                    <button 
                      onClick={() => console.log('Triggering dreaming agent')}
                      className="bg-purple-600 hover:bg-purple-700 px-4 py-2 rounded-md text-sm"
                    >
                      Run Memory Consolidation Now
                    </button>
                  </div>
                </div>
              </div>
              
              {/* WASM Plugins */}
              <div className="bg-gray-700/50 rounded-lg p-6 mb-8">
                <h3 className="font-medium text-lg mb-4 flex items-center">
                  <span className="w-3 h-3 bg-blue-500 rounded-full mr-2"></span>
                  WASM Plugins
                </h3>
                
                <div className="space-y-4">
                  {mockPlugins.map((plugin) => (
                    <div key={plugin.id} className="bg-gray-800/50 p-4 rounded-lg">
                      <div className="flex justify-between items-start">
                        <div>
                          <h4 className="font-medium">{plugin.name}</h4>
                          <p className="text-sm text-gray-400">v{plugin.version}</p>
                        </div>
                        <button 
                          onClick={() => console.log(`Reloading ${plugin.name}`)}
                          className="bg-blue-600 hover:bg-blue-700 px-3 py-1 rounded-md text-xs"
                        >
                          Reload
                        </button>
                      </div>
                      
                      <div className="mt-3">
                        <p className="text-sm text-gray-400 mb-2">Permissions:</p>
                        <div className="flex flex-wrap gap-2">
                          {plugin.permissions.map((permission, index) => (
                            <span key={index} className="bg-gray-700 px-2 py-1 rounded-md text-xs">
                              {permission}
                            </span>
                          ))}
                        </div>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
              
              {/* Encrypted E2E Backup */}
              <div className="bg-gray-700/50 rounded-lg p-6">
                <h3 className="font-medium text-lg mb-4 flex items-center">
                  <span className="w-3 h-3 bg-green-500 rounded-full mr-2"></span>
                  Encrypted E2E Backup
                </h3>
                
                <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                  <div>
                    <p className="text-gray-400 mb-4">Last backup details</p>
                    <div className="space-y-3">
                      <div className="flex justify-between">
                        <span>Date:</span> 
                        <span>{mockBackupInfo.lastBackup}</span>
                      </div>
                      <div className="flex justify-between">
                        <span>Size:</span>
                        <span>{mockBackupInfo.backupSize}</span>
                      </div>
                    </div>
                  </div>
                  
                  <div className="space-y-4">
                    <div className="bg-gray-800/50 p-4 rounded-lg">
                      <h4 className="font-medium mb-2">Export Backup</h4>
                      <p className="text-sm text-gray-400 mb-3">Create a secure encrypted backup of your data</p>
                      <button 
                        onClick={() => console.log('Creating encrypted backup')}
                        className="bg-green-600 hover:bg-green-700 px-4 py-2 rounded-md text-sm"
                      >
                        Export Backup
                      </button>
                    </div>
                    
                    <div className="bg-gray-800/50 p-4 rounded-lg">
                      <h4 className="font-medium mb-2">Restore Backup</h4>
                      <p className="text-sm text-gray-400 mb-3">Import a previously created backup</p>
                      <button 
                        onClick={() => console.log('Restoring encrypted backup')}
                        className="bg-yellow-600 hover:bg-yellow-700 px-4 py-2 rounded-md text-sm"
                      >
                        Restore Backup
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default Dashboard;