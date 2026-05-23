// Background service worker for future sync functionality
chrome.runtime.onInstalled.addListener(() => {
  console.log('SS Panel extension installed');
});

// Listen for messages from newtab or settings pages
chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  if (message.type === 'SYNC_NOW') {
    // Placeholder for background sync logic
    sendResponse({ status: 'ok' });
  }
  return true;
});

export {};
