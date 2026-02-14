// Shared sidebar logic - loaded on all authenticated pages
// Depends on: config.js, api.js

let sidebarPollInterval = null;

async function loadSidebarAccounts() {
    const container = document.getElementById("sidebar-accounts");
    if (!container) return;

    try {
        const data = await apiGetAuth("/banking/accounts");
        const accounts = data.accounts || [];

        if (accounts.length === 0) {
            container.innerHTML = "";
            return;
        }

        // Group accounts by institution
        const grouped = {};
        for (const acct of accounts) {
            if (!grouped[acct.institution_name]) {
                grouped[acct.institution_name] = [];
            }
            grouped[acct.institution_name].push(acct);
        }

        const txnActive = window.location.pathname === "/transactions" ? " active" : "";
        let html = `<div class="sidebar-section-label"><a href="/transactions" class="sidebar-section-link${txnActive}">Accounts</a>`;
        html += '<button class="btn-sync-all" id="sync-all-btn" title="Sync All">&#x21bb;</button>';
        html += '</div>';

        for (const [institution, accts] of Object.entries(grouped)) {
            html += `<div class="sidebar-institution">${escapeHtml(institution)}</div>`;
            for (const acct of accts) {
                const syncClass = acct.sync_status === "syncing" ? " syncing" : "";
                const activeClass = window.location.pathname === `/accounts/${acct.id}` ? " active" : "";
                let syncedText = "Never synced";
                if (acct.last_synced_at) {
                    const d = new Date(acct.last_synced_at + "Z");
                    syncedText = d.toLocaleString();
                }
                html += `<div class="sidebar-account${activeClass}${syncClass}">`;
                html += `<a href="/accounts/${acct.id}" class="account-label"><span class="account-label-name">${escapeHtml(acct.name)}</span><span class="account-label-synced">${syncedText}</span></a>`;
                html += `<button class="btn-sync-account" data-account-id="${acct.id}" title="Sync">&#x21bb;</button>`;
                html += `</div>`;
            }
        }

        container.innerHTML = html;

        // Bind sync buttons
        container.querySelectorAll(".btn-sync-account").forEach(btn => {
            btn.addEventListener("click", async (e) => {
                e.preventDefault();
                e.stopPropagation();
                const accountId = btn.dataset.accountId;
                try {
                    await apiPostAuth(`/banking/accounts/${accountId}/sync`, {});
                    loadSidebarAccounts();
                    startSidebarPolling();
                } catch (err) {
                    console.error("Sync failed:", err);
                }
            });
        });

        const syncAllBtn = document.getElementById("sync-all-btn");
        if (syncAllBtn) {
            syncAllBtn.addEventListener("click", async (e) => {
                e.preventDefault();
                try {
                    await apiPostAuth("/banking/sync", {});
                    loadSidebarAccounts();
                    startSidebarPolling();
                } catch (err) {
                    console.error("Sync all failed:", err);
                }
            });
        }

        // Poll while any account is syncing
        const anySyncing = accounts.some(a => a.sync_status === "syncing");
        if (anySyncing) {
            startSidebarPolling();
        } else {
            stopSidebarPolling();
        }
    } catch (err) {
        console.error("Failed to load sidebar accounts:", err);
    }
}

function startSidebarPolling() {
    if (!sidebarPollInterval) {
        sidebarPollInterval = setInterval(loadSidebarAccounts, 2000);
    }
}

function stopSidebarPolling() {
    if (sidebarPollInterval) {
        clearInterval(sidebarPollInterval);
        sidebarPollInterval = null;
    }
}

// Auto-initialize
loadSidebarAccounts();
