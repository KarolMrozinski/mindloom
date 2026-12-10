import React, { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';

interface ProposedAction {
  id: string;
  title: string;
  description: string;
  command_or_text: string;
  risk_level: string;
}

const FloatingPill = () => {
  const [isVisible, setIsVisible] = useState(false);
  const [activeTab, setActiveTab] = useState<'actions' | 'info'>('actions');
  const [proposedAction, setProposedAction] = useState<ProposedAction | null>(null);

  useEffect(() => {
    // Mock initialization - in real app this would connect to Tauri
    const mockAction: ProposedAction = {
      id: "action_001",
      title: "Fix compilation error",
      description: "This will run cargo check to identify issues in your Rust project",
      command_or_text: "cargo check",
      risk_level: "low"
    };
    
    setProposedAction(mockAction);
    setIsVisible(true);
  }, []);

  const handleApproveAction = async () => {
    if (proposedAction) {
      try {
        // In real app, this would call Tauri command
        console.log(`Executing action: ${proposedAction.command_or_text}`);
        // await invoke('approve_and_execute_action', { 
        //   actionId: proposedAction.id,
        //   commandOrText: proposedAction.command_or_text
        // });
        setIsVisible(false);
      } catch (error) {
        console.error('Failed to execute action:', error);
      }
    }
  };

  const handleRejectAction = () => {
    setProposedAction(null);
    setIsVisible(false);
  };

  return (
    <AnimatePresence>
      {isVisible && (
        <motion.div
          initial={{ opacity: 0, y: -20 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -20 }}
          className="fixed bottom-4 right-4 z-50 w-80 bg-white dark:bg-gray-800 rounded-lg shadow-xl border border-gray-200 dark:border-gray-700 overflow-hidden"
        >
          <div className="p-4">
            <h3 className="font-semibold text-gray-900 dark:text-white mb-2">System Action Proposed</h3>
            
            {proposedAction ? (
              <div className="space-y-3">
                <div className="flex items-start justify-between">
                  <div>
                    <h4 className="font-medium text-gray-900 dark:text-white">{proposedAction.title}</h4>
                    <p className="text-sm text-gray-600 dark:text-gray-300 mt-1">{proposedAction.description}</p>
                  </div>
                </div>
                
                <div className="bg-gray-50 dark:bg-gray-700 rounded p-3">
                  <code className="text-xs font-mono text-gray-800 dark:text-gray-200 break-all">
                    {proposedAction.command_or_text}
                  </code>
                </div>
                
                <div className="flex justify-between items-center pt-2">
                  <span className={`px-2 py-1 rounded-full text-xs font-medium ${
                    proposedAction.risk_level === 'low' 
                      ? 'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-200'
                      : proposedAction.risk_level === 'medium'
                      ? 'bg-yellow-100 text-yellow-800 dark:bg-yellow-900 dark:text-yellow-200'
                      : 'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-200'
                  }`}>
                    {proposedAction.risk_level} risk
                  </span>
                  
                  <div className="flex space-x-2">
                    <button 
                      onClick={handleRejectAction}
                      className="px-3 py-1 text-sm rounded-md bg-gray-200 hover:bg-gray-300 dark:bg-gray-600 dark:hover:bg-gray-500 transition-colors"
                    >
                      Reject
                    </button>
                    <button 
                      onClick={handleApproveAction}
                      className="px-3 py-1 text-sm rounded-md bg-blue-600 hover:bg-blue-700 text-white transition-colors"
                    >
                      Execute
                    </button>
                  </div>
                </div>
              </div>
            ) : (
              <p className="text-gray-600 dark:text-gray-300">No action proposed</p>
            )}
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
};

export default FloatingPill;