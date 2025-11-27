import React from 'react';

interface WebGPUHelpDialogProps {
  isOpen: boolean;
  onClose: () => void;
  errorType?: 'not-supported' | 'device-lost' | 'software-rendering' | 'general';
}

export const WebGPUHelpDialog: React.FC<WebGPUHelpDialogProps> = ({
  isOpen,
  onClose,
  errorType = 'general',
}) => {
  if (!isOpen) return null;

  const getTitle = () => {
    switch (errorType) {
      case 'not-supported':
        return 'WebGPU Not Supported';
      case 'device-lost':
        return 'GPU Device Lost';
      case 'software-rendering':
        return 'Software Rendering Detected';
      default:
        return 'WebGPU Troubleshooting';
    }
  };

  const getDescription = () => {
    switch (errorType) {
      case 'not-supported':
        return 'Your browser does not support WebGPU. Please use a compatible browser or enable WebGPU flags.';
      case 'device-lost':
        return 'The GPU device was lost. This usually happens when hardware acceleration is disabled or GPU drivers crash.';
      case 'software-rendering':
        return 'WebGPU is running in software mode, which is very slow. Enable hardware acceleration for better performance.';
      default:
        return 'WebGPU may not be working correctly. Follow the steps below to enable hardware acceleration.';
    }
  };

  return (
    <div
      className="fixed inset-0 bg-black/70 flex items-center justify-center z-50"
      onClick={onClose}
    >
      <div
        className="bg-gray-900 rounded-lg shadow-xl max-w-2xl w-full mx-4 max-h-[90vh] overflow-y-auto"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-gray-700">
          <h2 className="text-xl font-bold text-white">{getTitle()}</h2>
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-white text-2xl leading-none"
          >
            &times;
          </button>
        </div>

        {/* Content */}
        <div className="px-6 py-4 space-y-6">
          <p className="text-gray-300">{getDescription()}</p>

          {/* Chrome Flags Section */}
          <div className="space-y-3">
            <h3 className="text-lg font-semibold text-white">Chrome Settings</h3>
            <p className="text-gray-400 text-sm">
              Copy and paste the following URLs into Chrome's address bar:
            </p>

            <div className="space-y-2">
              <FlagItem
                url="chrome://flags/#ignore-gpu-blocklist"
                name="Override software rendering list"
                description="Forces Chrome to use GPU even if your GPU is on the blocklist"
              />
              <FlagItem
                url="chrome://flags/#enable-vulkan"
                name="Vulkan"
                description="Enables Vulkan graphics API for better WebGPU support"
              />
              <FlagItem
                url="chrome://flags/#enable-unsafe-webgpu"
                name="Unsafe WebGPU Support"
                description="Enables experimental WebGPU features"
              />
            </div>
          </div>

          {/* Diagnostic Section */}
          <div className="space-y-3">
            <h3 className="text-lg font-semibold text-white">Diagnostics</h3>
            <p className="text-gray-400 text-sm">
              Check your GPU status and capabilities:
            </p>
            <div className="bg-gray-800 rounded p-3">
              <code className="text-blue-400 select-all">chrome://gpu</code>
              <p className="text-gray-500 text-xs mt-1">
                Shows detailed GPU information and feature status
              </p>
            </div>
          </div>

          {/* Steps Section */}
          <div className="space-y-3">
            <h3 className="text-lg font-semibold text-white">Steps to Fix</h3>
            <ol className="list-decimal list-inside space-y-2 text-gray-300">
              <li>Open <code className="text-blue-400">chrome://flags</code> in a new tab</li>
              <li>Search for each flag listed above</li>
              <li>Set each flag to <span className="text-green-400 font-medium">Enabled</span></li>
              <li>Click the <span className="text-blue-400 font-medium">Relaunch</span> button at the bottom</li>
              <li>Return to this page after Chrome restarts</li>
            </ol>
          </div>

          {/* Alternative Browsers */}
          <div className="space-y-3">
            <h3 className="text-lg font-semibold text-white">Alternative Browsers</h3>
            <p className="text-gray-400 text-sm">
              WebGPU is also supported in:
            </p>
            <ul className="list-disc list-inside text-gray-300 space-y-1">
              <li>Microsoft Edge (Chromium-based)</li>
              <li>Chrome Canary (latest features)</li>
              <li>Firefox Nightly (with flags)</li>
            </ul>
          </div>

          {/* Warning */}
          <div className="bg-yellow-900/30 border border-yellow-600/50 rounded-lg p-4">
            <div className="flex items-start gap-3">
              <span className="text-yellow-500 text-xl">!</span>
              <div>
                <p className="text-yellow-200 font-medium">Important</p>
                <p className="text-yellow-300/80 text-sm mt-1">
                  After changing Chrome flags, you must restart the browser completely.
                  If problems persist, try updating your GPU drivers.
                </p>
              </div>
            </div>
          </div>
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-gray-700 flex justify-end gap-3">
          <button
            onClick={() => window.open('chrome://gpu', '_blank')}
            className="px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded transition-colors"
          >
            Open chrome://gpu
          </button>
          <button
            onClick={onClose}
            className="px-4 py-2 bg-blue-600 hover:bg-blue-500 text-white rounded transition-colors"
          >
            Close
          </button>
        </div>
      </div>
    </div>
  );
};

interface FlagItemProps {
  url: string;
  name: string;
  description: string;
}

const FlagItem: React.FC<FlagItemProps> = ({ url, name, description }) => {
  const copyToClipboard = () => {
    navigator.clipboard.writeText(url).then(() => {
      // Could add a toast notification here
    });
  };

  return (
    <div className="bg-gray-800 rounded p-3 flex items-start justify-between gap-4">
      <div className="flex-1 min-w-0">
        <code className="text-blue-400 text-sm break-all select-all">{url}</code>
        <p className="text-white font-medium text-sm mt-1">{name}</p>
        <p className="text-gray-500 text-xs">{description}</p>
      </div>
      <button
        onClick={copyToClipboard}
        className="px-2 py-1 bg-gray-700 hover:bg-gray-600 text-gray-300 text-xs rounded flex-shrink-0"
        title="Copy URL"
      >
        Copy
      </button>
    </div>
  );
};

export default WebGPUHelpDialog;
