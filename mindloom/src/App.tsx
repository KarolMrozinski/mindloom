import React, { useState, useEffect } from 'react';
import './App.css';

// Define types for our data structures
interface SearchResult {
  id: number;
  content: string;
  score: number;
  metadata: Record<string, any>;
}

interface SessionInfo {
  id: number;
  title: string;
  startTime: number;
  durationMins: number;
  itemsCount: number;
}

const App = () => {
  const [isFocused, setIsFocused] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [activeMode, setActiveMode] = useState<'search' | 'chat' | 'session'>('search');
  const [searchResults, setSearchResults] = useState<SearchResult[]>([]);
  const [isSearching, setIsSearching] = useState(false);
  const [ragResponse, setRagResponse] = useState('');
  const [isStreaming, setIsStreaming] = useState(false);
  const [activeSessions, setActiveSessions] = useState<SessionInfo[]>([]);
  const [relatedNote, setRelatedNote] = useState<{path: string; title: string} | null>(null);

  // Simulate getting related note (this would come from Rust backend)
  useEffect(() => {
    // This would be replaced with actual Tauri calls
    if (searchQuery.length > 0) {
      setTimeout(() => {
        setRelatedNote({
          path: "MindLoom/Projects/MindLoom.md",
          title: "MindLoom Project"
        });
      }, 500);
    } else {
      setRelatedNote(null);
    }
  }, [searchQuery]);

  // Simulate search functionality
  const handleSearch = async () => {
    if (!searchQuery.trim()) return;
    
    setIsSearching(true);
    setSearchResults([]);
    
    // This would be replaced with actual Tauri calls
    setTimeout(() => {
      setSearchResults([
        {
          id: 1,
          content: "This is a sample search result from your context.",
          score: 0.95,
          metadata: { source: 'screen_capture', timestamp: Date.now() }
        },
        {
          id: 2,
          content: "Another relevant piece of information found in your activities.",
          score: 0.87,
          metadata: { source: 'clipboard', timestamp: Date.now() - 3600000 }
        }
      ]);
      setIsSearching(false);
    }, 1000);
  };

  // Simulate RAG streaming
  const handleAskRag = async () => {
    if (!searchQuery.trim()) return;
    
    setIsStreaming(true);
    setRagResponse('');
    
    // This would be replaced with actual Tauri calls using app.emit for streaming tokens
    const mockTokens = [
      "Based on your recent activities, I found ",
      "several key insights from your work session. ",
      "Here's what I've analyzed...",
      "\n\n**Key Findings:**\n- Your focus was primarily on development tasks.\n- You've been working with Rust and TypeScript components.",
      "\n\nI recommend reviewing the code patterns you've established in your projects."
    ];
    
    let response = '';
    for (const token of mockTokens) {
      response += token;
      setRagResponse(response);
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    
    setIsStreaming(false);
  };

  // Simulate getting active sessions
  useEffect(() => {
    setActiveSessions([
      {
        id: 1,
        title: "MindLoom Development",
        startTime: Date.now() - 3600000, // 1 hour ago
        durationMins: 65,
        itemsCount: 24
      }
    ]);
  }, []);

  return (
    <div className="app-container">
      {/* Command Palette Header */}
      <div className="header">
        <div className="mode-switcher">
          <button 
            className={`mode-btn ${activeMode === 'search' ? 'active' : ''}`}
            onClick={() => setActiveMode('search')}
          >
            Search & Timeline
          </button>
          <button 
            className={`mode-btn ${activeMode === 'chat' ? 'active' : ''}`}
            onClick={() => setActiveMode('chat')}
          >
            Ask MindLoom (RAG)
          </button>
          <button 
            className={`mode-btn ${activeMode === 'session' ? 'active' : ''}`}
            onClick={() => setActiveMode('session')}
          >
            Live Session
          </button>
        </div>
        
        <div className="search-container">
          <input
            type="text"
            placeholder="Search or ask MindLoom..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            onFocus={() => setIsFocused(true)}
            onBlur={() => setTimeout(() => setIsFocused(false), 200)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') {
                if (activeMode === 'chat') {
                  handleAskRag();
                } else {
                  handleSearch();
                }
              }
            }}
            className="search-input"
          />
          
          {relatedNote && (
            <div className="related-note-badge">
              ⚡ Related to [[{relatedNote.title}]]
            </div>
          )}
        </div>
      </div>

      {/* Content based on active mode */}
      <div className="content-area">
        {activeMode === 'search' && (
          <div className="search-content">
            {isSearching ? (
              <div className="loading">🔍 Searching your memory...</div>
            ) : searchResults.length > 0 ? (
              <div className="results-list">
                {searchResults.map((result) => (
                  <div key={result.id} className="result-item">
                    <div className="result-content">{result.content}</div>
                    <div className="result-meta">
                      <span>Source: {result.metadata.source}</span>
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="empty-state">
                <p>Start typing to search your memory...</p>
                <p className="hint">Try searching for "Rust implementation" or "project planning"</p>
              </div>
            )}
          </div>
        )}

        {activeMode === 'chat' && (
          <div className="rag-content">
            <div className="chat-input-area">
              <input
                type="text"
                placeholder="Ask MindLoom about your context..."
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                className="chat-input"
              />
              <button 
                onClick={handleAskRag}
                disabled={!searchQuery.trim() || isStreaming}
                className="ask-button"
              >
                {isStreaming ? '🧠 Thinking...' : 'Ask'}
              </button>
            </div>
            
            {ragResponse && (
              <div className="chat-response">
                <div className="response-content markdown-body" dangerouslySetInnerHTML={{__html: ragResponse.replace(/\n/g, '<br/>')}} />
              </div>
            )}
          </div>
        )}

        {activeMode === 'session' && (
          <div className="session-content">
            <div className="active-sessions">
              <h3>Active Sessions</h3>
              {activeSessions.length > 0 ? (
                activeSessions.map((session) => (
                  <div key={session.id} className="session-item">
                    <div className="session-info">
                      <h4>{session.title}</h4>
                      <p>Started: {(new Date(session.startTime)).toLocaleTimeString()}</p>
                      <p>Duration: {session.durationMins} minutes</p>
                      <p>Items: {session.itemsCount}</p>
                    </div>
                    <button className="synthesize-button">
                      Synthesize & Save
                    </button>
                  </div>
                ))
              ) : (
                <p>No active sessions found.</p>
              )}
            </div>
            
            <div className="quick-actions">
              <h3>Quick Actions</h3>
              <button className="quick-action-btn">Create New Session</button>
              <button className="quick-action-btn">Pause Recording</button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};

export default App;