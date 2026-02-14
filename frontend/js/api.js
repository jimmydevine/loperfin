// Apply saved theme immediately to prevent flash
(function() {
    var saved = localStorage.getItem("loperfin_theme");
    if (saved === "dark") {
        document.documentElement.setAttribute("data-theme", "dark");
    }
})();

function applyTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("loperfin_theme", theme);
}

// API helper functions
// Requires config.js to be loaded first (defines API_BASE)

async function apiPost(endpoint, body) {
    const response = await fetch(`${API_BASE}${endpoint}`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
    });
    const data = await response.json();
    if (!response.ok) {
        throw { status: response.status, message: data.error || "Unknown error" };
    }
    return data;
}

function authHeaders() {
    return {
        "Content-Type": "application/json",
        "Authorization": `Bearer ${getToken()}`,
    };
}

async function apiGetAuth(endpoint) {
    const response = await fetch(`${API_BASE}${endpoint}`, {
        method: "GET",
        headers: authHeaders(),
    });
    const data = await response.json();
    if (!response.ok) {
        if (response.status === 401) {
            clearToken();
            window.location.href = "/";
            return;
        }
        throw { status: response.status, message: data.error || "Unknown error" };
    }
    return data;
}

async function apiPutAuth(endpoint, body) {
    const response = await fetch(`${API_BASE}${endpoint}`, {
        method: "PUT",
        headers: authHeaders(),
        body: JSON.stringify(body),
    });
    const data = await response.json();
    if (!response.ok) {
        if (response.status === 401) {
            clearToken();
            window.location.href = "/";
            return;
        }
        throw { status: response.status, message: data.error || "Unknown error" };
    }
    return data;
}

async function apiPostAuth(endpoint, body) {
    const response = await fetch(`${API_BASE}${endpoint}`, {
        method: "POST",
        headers: authHeaders(),
        body: JSON.stringify(body),
    });
    const data = await response.json();
    if (!response.ok) {
        if (response.status === 401) {
            clearToken();
            window.location.href = "/";
            return;
        }
        throw { status: response.status, message: data.error || "Unknown error" };
    }
    return data;
}

async function apiDeleteAuth(endpoint) {
    const response = await fetch(`${API_BASE}${endpoint}`, {
        method: "DELETE",
        headers: authHeaders(),
    });
    const data = await response.json();
    if (!response.ok) {
        if (response.status === 401) {
            clearToken();
            window.location.href = "/";
            return;
        }
        throw { status: response.status, message: data.error || "Unknown error" };
    }
    return data;
}

function setToken(token) {
    localStorage.setItem("loperfin_token", token);
}

function getToken() {
    return localStorage.getItem("loperfin_token");
}

function clearToken() {
    localStorage.removeItem("loperfin_token");
}

function requireAuth() {
    if (!getToken()) {
        window.location.href = "/";
    }
}

function logout() {
    clearToken();
    window.location.href = "/";
}

function showMessage(elementId, text, type) {
    const el = document.getElementById(elementId);
    el.textContent = text;
    el.className = `message ${type} visible`;
}

function hideMessage(elementId) {
    const el = document.getElementById(elementId);
    el.className = "message";
}

function escapeHtml(str) {
    const div = document.createElement("div");
    div.textContent = str;
    return div.innerHTML;
}
