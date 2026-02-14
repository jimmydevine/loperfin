requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

// ---- Connected Accounts ----

let bankingConfig = null;
let availableSubtypes = [];

async function loadBankingConfig() {
    if (bankingConfig) return bankingConfig;
    bankingConfig = await apiGetAuth("/banking/config");
    return bankingConfig;
}

async function loadSubtypes() {
    try {
        const data = await apiGetAuth("/banking/subtypes");
        availableSubtypes = data.subtypes || [];
    } catch (err) {
        availableSubtypes = [];
    }
}

function buildSubtypeOptions(currentSubtype) {
    const subtypes = availableSubtypes.slice();
    if (currentSubtype && !subtypes.includes(currentSubtype)) {
        subtypes.push(currentSubtype);
        subtypes.sort();
    }
    return subtypes.map(s =>
        `<option value="${escapeHtml(s)}"${s === currentSubtype ? ' selected' : ''}>${escapeHtml(s)}</option>`
    ).join("");
}

async function loadAccounts() {
    const listEl = document.getElementById("account-list");
    try {
        const data = await apiGetAuth("/banking/accounts");
        if (!data.accounts || data.accounts.length === 0) {
            listEl.innerHTML = '<div class="no-accounts">No connected accounts</div>';
            return;
        }
        listEl.innerHTML = data.accounts.map(acct => `
            <div class="account-item">
                <div class="account-info">
                    <div class="account-name">${escapeHtml(acct.institution_name)} - ${escapeHtml(acct.name)}</div>
                    <div class="account-detail">
                        ${escapeHtml(acct.account_type)} /
                        <select class="subtype-select" data-account-id="${escapeHtml(acct.provider_account_id)}">
                            ${buildSubtypeOptions(acct.account_subtype)}
                        </select>
                        ${acct.last_four ? ' (...' + escapeHtml(acct.last_four) + ')' : ''}
                    </div>
                </div>
                ${acct.provider !== "simplefin" ? `<button class="btn-remove" data-account-id="${escapeHtml(acct.provider_account_id)}">Remove</button>` : ''}
            </div>
        `).join("");

        listEl.querySelectorAll(".subtype-select").forEach(select => {
            select.addEventListener("change", async () => {
                const accountId = select.dataset.accountId;
                try {
                    await apiPutAuth(`/banking/accounts/${accountId}/subtype`, { subtype: select.value });
                } catch (err) {
                    showMessage("accounts-msg", err.message || "Failed to update subtype", "error");
                    await loadAccounts();
                }
            });
        });

        listEl.querySelectorAll(".btn-remove").forEach(btn => {
            btn.addEventListener("click", async () => {
                const accountId = btn.dataset.accountId;
                btn.disabled = true;
                btn.textContent = "Removing...";
                try {
                    await apiDeleteAuth(`/banking/accounts/${accountId}`);
                    await loadAccounts();
                } catch (err) {
                    showMessage("accounts-msg", err.message || "Failed to remove account", "error");
                    btn.disabled = false;
                    btn.textContent = "Remove";
                }
            });
        });
    } catch (err) {
        listEl.innerHTML = '<div class="no-accounts">Failed to load accounts</div>';
    }
}

// ---- Teller connect flow ----

async function connectTeller() {
    hideMessage("accounts-msg");
    const config = await loadBankingConfig();

    const tellerConnect = TellerConnect.setup({
        applicationId: config.teller.application_id,
        environment: config.teller.environment,
        onSuccess: async (enrollment) => {
            try {
                await apiPostAuth("/banking/teller/enroll", {
                    access_token: enrollment.accessToken,
                    enrollment_id: enrollment.enrollment.id,
                    institution_name: enrollment.enrollment.institution.name,
                });
                await loadAccounts();
                showMessage("accounts-msg", "Bank account connected successfully", "success");
            } catch (err) {
                showMessage("accounts-msg", err.message || "Failed to save enrollment", "error");
            }
        },
        onExit: () => {},
    });

    tellerConnect.open();
}

// ---- Plaid connect flow ----

async function connectPlaid() {
    hideMessage("accounts-msg");

    try {
        const data = await apiPostAuth("/banking/plaid/link-token", {});
        const handler = Plaid.create({
            token: data.link_token,
            onSuccess: async (publicToken, metadata) => {
                try {
                    await apiPostAuth("/banking/plaid/exchange", {
                        public_token: publicToken,
                        institution_name: metadata.institution.name,
                    });
                    await loadAccounts();
                    showMessage("accounts-msg", "Bank account connected successfully", "success");
                } catch (err) {
                    showMessage("accounts-msg", err.message || "Failed to save enrollment", "error");
                }
            },
            onExit: () => {},
        });
        handler.open();
    } catch (err) {
        showMessage("accounts-msg", err.message || "Failed to initialize Plaid", "error");
    }
}

// ---- Build connect buttons based on available providers ----

async function setupConnectButtons() {
    const container = document.getElementById("connect-buttons");
    try {
        const config = await loadBankingConfig();
        const providers = config.providers || [];

        if (providers.length === 0) {
            return;
        }

        if (providers.length === 1) {
            const btn = document.createElement("button");
            btn.type = "button";
            btn.className = "btn btn-primary";
            btn.textContent = "Connect Bank Account";
            btn.addEventListener("click", () => {
                if (providers[0] === "teller") connectTeller();
                else if (providers[0] === "plaid") connectPlaid();
            });
            container.appendChild(btn);
        } else {
            providers.forEach(provider => {
                const btn = document.createElement("button");
                btn.type = "button";
                btn.className = "btn btn-primary btn-connect-provider";
                if (provider === "teller") {
                    btn.textContent = "Connect via Teller";
                    btn.addEventListener("click", connectTeller);
                } else if (provider === "plaid") {
                    btn.textContent = "Connect via Plaid";
                    btn.addEventListener("click", connectPlaid);
                }
                container.appendChild(btn);
            });
        }
    } catch (err) {
        container.innerHTML = '<div class="no-accounts">Failed to load provider config</div>';
    }
}

// Initialize on page load
setupConnectButtons();
loadSubtypes().then(() => loadAccounts());

// ---- Profile ----

(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("name").value = data.user.name;
        document.getElementById("email").value = data.user.email;
        document.getElementById("user-name").textContent = data.user.name;
        document.getElementById("theme-select").value = data.user.theme;
        applyTheme(data.user.theme);
    } catch (err) {
        // auth redirect handled by apiGetAuth
    }
})();

document.getElementById("profile-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("profile-msg");

    const name = document.getElementById("name").value;
    const email = document.getElementById("email").value;
    const btn = document.getElementById("profile-btn");

    btn.disabled = true;
    btn.textContent = "Saving...";

    try {
        const theme = document.getElementById("theme-select").value;
        const data = await apiPutAuth("/user/profile", { name, email, theme });
        showMessage("profile-msg", "Profile updated successfully", "success");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {
        showMessage("profile-msg", err.message || "Update failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Save Profile";
    }
});

// Theme: instant preview + auto-save
document.getElementById("theme-select").addEventListener("change", async (e) => {
    applyTheme(e.target.value);
    try {
        await apiPutAuth("/user/profile", {
            name: document.getElementById("name").value,
            email: document.getElementById("email").value,
            theme: e.target.value,
        });
    } catch (err) {
        // theme is already applied locally via localStorage
    }
});

// Change password
document.getElementById("password-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("password-msg");

    const currentPassword = document.getElementById("current-password").value;
    const newPassword = document.getElementById("new-password").value;
    const confirmPassword = document.getElementById("confirm-password").value;
    const btn = document.getElementById("password-btn");

    if (newPassword !== confirmPassword) {
        showMessage("password-msg", "New passwords do not match", "error");
        return;
    }

    btn.disabled = true;
    btn.textContent = "Changing...";

    try {
        await apiPutAuth("/user/password", {
            current_password: currentPassword,
            new_password: newPassword,
        });
        showMessage("password-msg", "Password changed successfully", "success");
        document.getElementById("current-password").value = "";
        document.getElementById("new-password").value = "";
        document.getElementById("confirm-password").value = "";
    } catch (err) {
        showMessage("password-msg", err.message || "Password change failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Change Password";
    }
});
