// Check URL params for token and email (user clicked reset link from email)
const params = new URLSearchParams(window.location.search);
const urlToken = params.get("token");
const urlEmail = params.get("email");

if (urlToken && urlEmail) {
    // Show the reset form (Phase 2)
    document.getElementById("request-phase").style.display = "none";
    document.getElementById("reset-phase").style.display = "block";
}

// Phase 1: Request reset email
document.getElementById("request-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("msg");

    const email = document.getElementById("email").value;
    const btn = document.getElementById("request-btn");

    btn.disabled = true;
    btn.textContent = "Sending...";

    try {
        const data = await apiPost("/auth/forgot-password", { email });
        showMessage("msg", data.message, "success");
    } catch (err) {
        showMessage("msg", err.message || "Request failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Send Reset Link";
    }
});

// Phase 2: Reset password with token
document.getElementById("reset-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("msg");

    const newPassword = document.getElementById("new-password").value;
    const confirmPassword = document.getElementById("confirm-password").value;
    const btn = document.getElementById("reset-btn");

    if (newPassword !== confirmPassword) {
        showMessage("msg", "Passwords do not match", "error");
        return;
    }

    btn.disabled = true;
    btn.textContent = "Resetting...";

    try {
        await apiPost("/auth/reset-password", {
            email: urlEmail,
            reset_token: urlToken,
            new_password: newPassword,
        });
        showMessage("msg", "Password reset successfully! Redirecting to login...", "success");
        setTimeout(() => {
            window.location.href = "/";
        }, 1500);
    } catch (err) {
        showMessage("msg", err.message || "Reset failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Reset Password";
    }
});
