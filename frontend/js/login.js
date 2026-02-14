// If already logged in, go straight to dashboard
if (getToken()) {
    window.location.href = "/dashboard";
}

document.getElementById("login-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("msg");

    const email = document.getElementById("email").value;
    const password = document.getElementById("password").value;
    const btn = document.getElementById("submit-btn");

    btn.disabled = true;
    btn.textContent = "Logging in...";

    try {
        const data = await apiPost("/auth/login", { email, password });
        setToken(data.token);
        showMessage("msg", "Login successful! Redirecting...", "success");
        setTimeout(() => { window.location.href = "/dashboard"; }, 500);
    } catch (err) {
        showMessage("msg", err.message || "Login failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Log In";
    }
});
