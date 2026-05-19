/**
 * Velterm - Minimal Frontend
 * 
 * This frontend ONLY:
 * - Receives RGBA bitmap frames from Rust and paints to canvas
 * - Captures keyboard/mouse/touch input and routes to Rust
 * - Handles clipboard copy/paste
 * - Displays mobile toolbar
 * 
 * NO terminal emulation logic. NO ANSI parsing. NO xterm.js.
 */

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// ─── State ───────────────────────────────────────────────────────────────────

let canvas, ctx, hiddenInput;
let canvasWidth = 0, canvasHeight = 0;
let isConnected = false;
let sessionId = null;
let pendingFrame = null;

// Cell metrics from Rust
let cellWidth = 8, cellHeight = 17;

// ─── Init ─────────────────────────────────────────────────────────────────────

async function init() {
    canvas = document.getElementById('terminal-canvas');
    ctx = canvas.getContext('2d', { alpha: false, desynchronized: true });
    hiddenInput = document.getElementById('hidden-input');
    
    setupCanvas();
    setupInput();
    setupConnectForm();
    setupMobileToolbar();
    await setupTauriEvents();
    
    // Request initial dimensions
    const dims = await invoke('get_cell_metrics');
    cellWidth = dims.cell_width;
    cellHeight = dims.cell_height;
    
    console.log('[velterm] initialized, cell:', cellWidth, 'x', cellHeight);
}

// ─── Canvas Setup ─────────────────────────────────────────────────────────────

function setupCanvas() {
    const root = document.getElementById('terminal-root');
    const dpr = window.devicePixelRatio || 1;
    
    canvasWidth = root.clientWidth;
    canvasHeight = root.clientHeight;
    
    canvas.width = canvasWidth * dpr;
    canvas.height = canvasHeight * dpr;
    canvas.style.width = canvasWidth + 'px';
    canvas.style.height = canvasHeight + 'px';
    
    ctx.scale(dpr, dpr);
    
    // Initial black fill
    ctx.fillStyle = '#1e1e1e';
    ctx.fillRect(0, 0, canvasWidth, canvasHeight);
    
    // Handle resize
    window.addEventListener('resize', debounce(async () => {
        const root = document.getElementById('terminal-root');
        canvasWidth = root.clientWidth;
        canvasHeight = root.clientHeight;
        
        const dpr = window.devicePixelRatio || 1;
        canvas.width = canvasWidth * dpr;
        canvas.height = canvasHeight * dpr;
        canvas.style.width = canvasWidth + 'px';
        canvas.style.height = canvasHeight + 'px';
        ctx.scale(dpr, dpr);
        
        if (sessionId) {
            await invoke('resize_terminal', {
                cols: Math.floor(canvasWidth / cellWidth),
                rows: Math.floor(canvasHeight / cellHeight),
                widthPx: canvasWidth,
                heightPx: canvasHeight
            });
        }
    }, 100));
}

// ─── Tauri Event Listeners ───────────────────────────────────────────────────

async function setupTauriEvents() {
    // Frame event from Rust: { seq, width, height, data: Uint8Array }
    await listen('terminal:frame', (event) => {
        const { width, height, data } = event.payload;
        paintFrame(width, height, data);
    });
    
    // Status updates
    await listen('terminal:status', (event) => {
        const { connected, host } = event.payload;
        document.getElementById('status-host').textContent = host || '';
        document.getElementById('status-conn').textContent = connected ? '🟢' : '⚪';
    });
    
    // Connection result
    await listen('terminal:connected', (event) => {
        const { success, error, id } = event.payload;
        if (success) {
            sessionId = id;
            isConnected = true;
            document.getElementById('connect-btn').disabled = true;
            document.getElementById('disconnect-btn').disabled = false;
        } else {
            alert('Connection failed: ' + error);
        }
    });
    
    // Disconnection
    await listen('terminal:disconnected', () => {
        sessionId = null;
        isConnected = false;
        document.getElementById('connect-btn').disabled = false;
        document.getElementById('disconnect-btn').disabled = true;
        // Clear canvas
        ctx.fillStyle = '#1e1e1e';
        ctx.fillRect(0, 0, canvasWidth, canvasHeight);
    });
    
    // Title updates
    await listen('terminal:title', (event) => {
        document.title = event.payload.title || 'Velterm';
    });
    
    // Bell
    await listen('terminal:bell', () => {
        // Visual flash
        canvas.style.boxShadow = '0 0 20px #ffcc00';
        setTimeout(() => canvas.style.boxShadow = '', 200);
    });
}

// ─── Frame Painting ───────────────────────────────────────────────────────────

function paintFrame(width, height, data) {
    // data is Uint8Array RGBA
    const imageData = new ImageData(new Uint8ClampedArray(data), width, height);
    ctx.putImageData(imageData, 0, 0);
}

// ─── Input Handling ───────────────────────────────────────────────────────────

function setupInput() {
    // Focus hidden input on canvas click (for mobile keyboard)
    canvas.addEventListener('pointerdown', () => {
        if (isConnected) {
            hiddenInput.disabled = false;
            hiddenInput.focus();
        }
    });
    
    // Keyboard input
    hiddenInput.addEventListener('keydown', async (e) => {
        if (!isConnected || !sessionId) return;
        e.preventDefault();
        
        const req = {
            sessionId,
            key: e.key,
            code: e.code,
            ctrl: e.ctrlKey,
            alt: e.altKey,
            shift: e.shiftKey,
            meta: e.metaKey,
            repeat: e.repeat
        };
        
        await invoke('input_key', req);
    });
    
    hiddenInput.addEventListener('beforeinput', async (e) => {
        if (!isConnected || !sessionId) return;
        if (e.data) {
            await invoke('input_text', { sessionId, text: e.data });
        }
    });
    
    // Mouse events
    canvas.addEventListener('pointermove', async (e) => {
        if (!isConnected || !sessionId) return;
        const rect = canvas.getBoundingClientRect();
        const x = e.clientX - rect.left;
        const y = e.clientY - rect.top;
        
        await invoke('input_mouse', {
            sessionId,
            event: 'move',
            button: e.button,
            xPx: x,
            yPx: y,
            ctrl: e.ctrlKey,
            shift: e.shiftKey,
            alt: e.altKey
        });
    });
    
    canvas.addEventListener('pointerdown', async (e) => {
        if (!isConnected || !sessionId) return;
        const rect = canvas.getBoundingClientRect();
        const x = e.clientX - rect.left;
        const y = e.clientY - rect.top;
        
        await invoke('input_mouse', {
            sessionId,
            event: 'down',
            button: e.button,
            xPx: x,
            yPx: y,
            ctrl: e.ctrlKey,
            shift: e.shiftKey,
            alt: e.altKey
        });
    });
    
    canvas.addEventListener('pointerup', async (e) => {
        if (!isConnected || !sessionId) return;
        const rect = canvas.getBoundingClientRect();
        const x = e.clientX - rect.left;
        const y = e.clientY - rect.top;
        
        await invoke('input_mouse', {
            sessionId,
            event: 'up',
            button: e.button,
            xPx: x,
            yPx: y,
            ctrl: e.ctrlKey,
            shift: e.shiftKey,
            alt: e.altKey
        });
    });
    
    // Wheel/scroll
    canvas.addEventListener('wheel', async (e) => {
        if (!isConnected || !sessionId) return;
        e.preventDefault();
        await invoke('input_scroll', {
            sessionId,
            deltaX: e.deltaX,
            deltaY: e.deltaY
        });
    }, { passive: false });
    
    // Copy/Paste
    document.addEventListener('copy', async (e) => {
        if (!isConnected || !sessionId) return;
        e.preventDefault();
        const text = await invoke('copy_selection', { sessionId });
        if (text) {
            await navigator.clipboard.writeText(text);
        }
    });
    
    document.addEventListener('paste', async (e) => {
        if (!isConnected || !sessionId) return;
        e.preventDefault();
        const text = e.clipboardData.getData('text');
        if (text) {
            await invoke('input_paste', { sessionId, text });
        }
    });
    
    // Context menu (right click)
    canvas.addEventListener('contextmenu', async (e) => {
        if (!isConnected || !sessionId) return;
        e.preventDefault();
        const text = await invoke('copy_selection', { sessionId });
        if (text) {
            await navigator.clipboard.writeText(text);
        }
    });
}

// ─── Connect Form ─────────────────────────────────────────────────────────────

function setupConnectForm() {
    const authType = document.getElementById('auth-type');
    const keyGroup = document.getElementById('key-file-group');
    
    authType.addEventListener('change', () => {
        keyGroup.style.display = authType.value === 'key' ? 'block' : 'none';
    });
    
    document.getElementById('connect-btn').addEventListener('click', async () => {
        const host = document.getElementById('host').value;
        const port = parseInt(document.getElementById('port').value) || 22;
        const username = document.getElementById('username').value;
        const authMethod = authType.value;
        const password = document.getElementById('password').value;
        const keyPath = document.getElementById('key-path').value;
        
        if (!host || !username) {
            alert('Host and username required');
            return;
        }
        
        const cols = Math.floor(canvasWidth / cellWidth);
        const rows = Math.floor(canvasHeight / cellHeight);
        
        await invoke('ssh_connect', {
            host,
            port,
            username,
            auth: authMethod === 'password' 
                ? { type: 'password', value: password }
                : { type: 'key', value: keyPath },
            cols,
            rows,
            widthPx: canvasWidth,
            heightPx: canvasHeight
        });
    });
    
    document.getElementById('disconnect-btn').addEventListener('click', async () => {
        if (sessionId) {
            await invoke('ssh_disconnect', { sessionId });
        }
    });
}

// ─── Mobile Toolbar ──────────────────────────────────────────────────────────

function setupMobileToolbar() {
    const toolbar = document.getElementById('mobile-toolbar');
    const buttons = [
        { label: 'Esc', key: 'Escape' },
        { label: 'Tab', key: 'Tab' },
        { label: 'Ctrl', key: 'Control' },
        { label: 'Alt', key: 'Alt' },
        { label: '/', key: '/' },
        { label: '-', key: '-' },
        { label: '~', key: '`' },
        { label: '|', key: '\\' },
        { key: 'ArrowUp', symbol: '▲' },
        { key: 'ArrowDown', symbol: '▼' },
        { key: 'ArrowLeft', symbol: '◀' },
        { key: 'ArrowRight', symbol: '▶' },
        { key: 'Paste', symbol: '📋', action: 'paste' }
    ];
    
    buttons.forEach(btn => {
        const el = document.createElement('button');
        el.className = 'tb-btn';
        el.textContent = btn.label || btn.symbol;
        el.dataset.key = btn.key;
        
        if (btn.action === 'paste') {
            el.addEventListener('click', async () => {
                if (!isConnected) return;
                const text = await navigator.clipboard.readText();
                if (text) {
                    await invoke('input_paste', { sessionId, text });
                }
            });
        } else {
            el.addEventListener('click', async () => {
                if (!isConnected) return;
                const key = btn.key;
                const isCtrl = key === 'Control';
                const isAlt = key === 'Alt';
                
                // Map special keys
                const keyMap = {
                    'Escape': 'Escape',
                    'Tab': 'Tab',
                    'Control': 'Control',
                    'Alt': 'Alt',
                    '/': '/',
                    '-': '-',
                    '`': '`',
                    '\\': '\\',
                    'ArrowUp': 'ArrowUp',
                    'ArrowDown': 'ArrowDown',
                    'ArrowLeft': 'ArrowLeft',
                    'ArrowRight': 'ArrowRight'
                };
                
                await invoke('input_key', {
                    sessionId,
                    key: keyMap[key] || key,
                    code: keyMap[key] || key,
                    ctrl: isCtrl,
                    alt: isAlt,
                    shift: false,
                    meta: false,
                    repeat: false
                });
            });
        }
        
        toolbar.appendChild(el);
    });
}

// ─── Utilities ────────────────────────────────────────────────────────────────

function debounce(fn, ms) {
    let timer;
    return (...args) => {
        clearTimeout(timer);
        timer = setTimeout(() => fn(...args), ms);
    };
}

// ─── Start ────────────────────────────────────────────────────────────────────

document.addEventListener('DOMContentLoaded', init);