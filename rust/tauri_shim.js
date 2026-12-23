/* Tauri bridge shim: exposes the same window.pywebview.api surface as the Python app. */
(function () {
  function attach() {
    if (!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke)) return false;
    if (window.__voxoraShimReady) return true;
    window.__voxoraShimReady = true;
    var invoke = window.__TAURI__.core.invoke;
    var call = function (method, args) {
      return invoke('bridge', { method: String(method), args: Array.prototype.slice.call(args || []) });
    };
    var api = new Proxy({}, {
      get: function (_target, name) {
        if (typeof name !== 'string') return undefined;
        return function () { return call(name, arguments); };
      }
    });
    window.pywebview = { api: api };

    // Frameless window: the whole top bar and the empty parts of the left rail move the
    // window (buttons, menus, lists and fields keep their normal click behavior).
    function isInteractive(target) {
      return !!(target.closest && target.closest('button, a, input, select, textarea, option, label, [role="button"], [role="tab"], .model-menu'));
    }
    function dragAllowed(target) {
      if (!target || !target.closest) return false;
      // Dialogs stay clickable; the dark backdrop around them moves the window.
      if (target.closest('.modal, .guide-dialog')) return false;
      if (isInteractive(target)) return false;
      if (target.closest('.modal-backdrop')) return true;
      if (target.closest('.pywebview-drag-region')) return true;
      return !!target.closest('.topbar, .rail');
    }
    window.__voxoraDragAllowed = dragAllowed;

    document.addEventListener('mousedown', function (event) {
      if (event.button !== 0) return;
      if (dragAllowed(event.target)) {
        call('drag_window', []).catch(function () {});
      }
    });
    document.addEventListener('dblclick', function (event) {
      if (dragAllowed(event.target)) {
        call('window_action', ['maximize']).catch(function () {});
      }
    });
    setTimeout(function () { window.dispatchEvent(new Event('pywebviewready')); }, 0);
    return true;
  }
  if (!attach()) {
    var timer = setInterval(function () { if (attach()) clearInterval(timer); }, 20);
  }
})();
