document.getElementById("register-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("msg");

    const name = document.getElementById("name").value;
    const email = document.getElementById("email").value;
    const password = document.getElementById("password").value;
    const confirmPassword = document.getElementById("confirm-password").value;
    const btn = document.getElementById("submit-btn");

    if (password !== confirmPassword) {
        showMessage("msg", "Passwords do not match", "error");
        return;
    }

    btn.disabled = true;
    btn.textContent = "Creating account...";

    try {
        await apiPost("/auth/register", { email, password, name });
        showMessage("msg", "Account created! Redirecting to login...", "success");
        setTimeout(() => {
            window.location.href = "/";
        }, 1500);
    } catch (err) {
        showMessage("msg", err.message || "Registration failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Create Account";
    }
});
