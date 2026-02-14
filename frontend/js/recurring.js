requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

let selectedIds = new Set();
let allRecurring = [];

const FREQ_DAYS = {
    "Weekly": 7,
    "Biweekly": 14,
    "Monthly": 30,
    "Quarterly": 90,
    "Semi-Annual": 180,
    "Annual": 365,
};

function isStale(item) {
    const interval = FREQ_DAYS[item.frequency];
    if (!interval || !item.last_seen) return false;
    const lastSeen = new Date(item.last_seen);
    const daysSince = (Date.now() - lastSeen.getTime()) / (1000 * 60 * 60 * 24);
    return daysSince > interval * 2;
}

function getFilteredRecurring() {
    const hideStale = document.getElementById("hide-stale").checked;
    if (!hideStale) return allRecurring;
    return allRecurring.filter(r => !isStale(r));
}

document.getElementById("hide-stale").addEventListener("change", () => {
    renderRecurring(getFilteredRecurring());
});

function updateMergeButton() {
    const btn = document.getElementById("merge-btn");
    if (selectedIds.size >= 2) {
        btn.style.display = "";
        btn.textContent = `Merge ${selectedIds.size} Selected`;
    } else {
        btn.style.display = "none";
    }
}

function renderRecurring(items) {
    const table = document.getElementById("recurring-table");
    const noMsg = document.getElementById("no-recurring");
    const tbody = document.getElementById("recurring-body");

    selectedIds.clear();
    updateMergeButton();
    document.getElementById("select-all").checked = false;

    if (!items || items.length === 0) {
        table.style.display = "none";
        noMsg.style.display = "";
        return;
    }

    noMsg.style.display = "none";
    table.style.display = "";

    tbody.innerHTML = items.map(r => {
        const display = r.payee && r.payee.trim() ? escapeHtml(r.payee) : escapeHtml(r.description);
        const childCount = (r.children_count || 0);
        const badge = childCount > 0
            ? ` <span class="merge-badge" data-parent-id="${r.id}">(+${childCount} merged)</span>`
            : "";
        return `<tr>
            <td style="width:32px; text-align:center"><input type="checkbox" class="merge-check" data-id="${r.id}"></td>
            <td>${display}${badge}</td>
            <td>${escapeHtml(r.frequency)}</td>
            <td class="amount-col">${formatCurrency(r.min_amount)}</td>
            <td class="amount-col">${formatCurrency(r.max_amount)}</td>
            <td class="amount-col">${formatCurrency(r.avg_amount)}</td>
            <td class="txn-date">${r.last_seen || ""}</td>
            <td><button class="btn-remove btn-dismiss" data-id="${r.id}">Not Recurring</button></td>
        </tr>`;
    }).join("");

    // Checkbox listeners
    tbody.querySelectorAll(".merge-check").forEach(cb => {
        cb.addEventListener("change", () => {
            if (cb.checked) selectedIds.add(cb.dataset.id);
            else selectedIds.delete(cb.dataset.id);
            updateMergeButton();
        });
    });

    // Dismiss listeners
    tbody.querySelectorAll(".btn-dismiss").forEach(btn => {
        btn.addEventListener("click", async () => {
            btn.disabled = true;
            btn.textContent = "Removing...";
            try {
                await apiDeleteAuth(`/banking/recurring/${btn.dataset.id}`);
                await loadRecurring();
            } catch (err) {
                showMessage("recurring-msg", err.message || "Failed to dismiss", "error");
                btn.disabled = false;
                btn.textContent = "Not Recurring";
            }
        });
    });

    // Merge badge expand listeners
    tbody.querySelectorAll(".merge-badge").forEach(badge => {
        badge.addEventListener("click", async () => {
            const parentId = badge.dataset.parentId;
            const parentRow = badge.closest("tr");

            // Toggle: if children are already showing, remove them
            const existing = tbody.querySelectorAll(`.child-row[data-parent="${parentId}"]`);
            if (existing.length > 0) {
                existing.forEach(r => r.remove());
                return;
            }

            try {
                const data = await apiGetAuth(`/banking/recurring/${parentId}/children`);
                const children = data.children || [];
                const childRows = children.map(c => {
                    const cDisplay = c.payee && c.payee.trim() ? escapeHtml(c.payee) : escapeHtml(c.description);
                    return `<tr class="child-row" data-parent="${parentId}">
                        <td></td>
                        <td class="child-indent">${cDisplay}</td>
                        <td>${escapeHtml(c.frequency)}</td>
                        <td class="amount-col">${formatCurrency(c.min_amount)}</td>
                        <td class="amount-col">${formatCurrency(c.max_amount)}</td>
                        <td class="amount-col">${formatCurrency(c.avg_amount)}</td>
                        <td class="txn-date">${c.last_seen || ""}</td>
                        <td><button class="btn-unmerge" data-id="${c.id}">Unmerge</button></td>
                    </tr>`;
                }).join("");

                parentRow.insertAdjacentHTML("afterend", childRows);

                // Unmerge listeners
                tbody.querySelectorAll(`.child-row[data-parent="${parentId}"] .btn-unmerge`).forEach(btn => {
                    btn.addEventListener("click", async () => {
                        btn.disabled = true;
                        btn.textContent = "...";
                        try {
                            const data = await apiDeleteAuth(`/banking/recurring/${btn.dataset.id}/merge`);
                            allRecurring = data.recurring || [];
                            renderRecurring(getFilteredRecurring());
                            showMessage("recurring-msg", "Entry unmerged", "success");
                        } catch (err) {
                            showMessage("recurring-msg", err.message || "Unmerge failed", "error");
                            btn.disabled = false;
                            btn.textContent = "Unmerge";
                        }
                    });
                });
            } catch (err) {
                showMessage("recurring-msg", err.message || "Failed to load children", "error");
            }
        });
    });
}

// Select-all checkbox
document.getElementById("select-all").addEventListener("change", (e) => {
    const checked = e.target.checked;
    document.querySelectorAll(".merge-check").forEach(cb => {
        cb.checked = checked;
        if (checked) selectedIds.add(cb.dataset.id);
        else selectedIds.delete(cb.dataset.id);
    });
    updateMergeButton();
});

// Merge button
document.getElementById("merge-btn").addEventListener("click", async () => {
    const ids = Array.from(selectedIds);
    if (ids.length < 2) return;

    const parentId = ids[0];
    const childIds = ids.slice(1);
    const btn = document.getElementById("merge-btn");
    btn.disabled = true;
    btn.textContent = "Merging...";

    try {
        const data = await apiPostAuth("/banking/recurring/merge", {
            parent_id: parentId,
            child_ids: childIds,
        });
        allRecurring = data.recurring || [];
        renderRecurring(getFilteredRecurring());
        showMessage("recurring-msg", `Merged ${ids.length} entries`, "success");
    } catch (err) {
        showMessage("recurring-msg", err.message || "Merge failed", "error");
    } finally {
        btn.disabled = false;
        updateMergeButton();
    }
});

async function loadRecurring() {
    try {
        const data = await apiGetAuth("/banking/recurring");
        allRecurring = data.recurring || [];
        renderRecurring(getFilteredRecurring());
    } catch (err) {
        showMessage("recurring-msg", err.message || "Failed to load", "error");
    }
}

document.getElementById("detect-btn").addEventListener("click", async () => {
    const btn = document.getElementById("detect-btn");
    btn.disabled = true;
    btn.textContent = "Analyzing...";
    hideMessage("recurring-msg");

    try {
        const data = await apiPostAuth("/banking/recurring/detect", {});
        allRecurring = data.recurring || [];
        renderRecurring(getFilteredRecurring());
        if (data.detected > 0) {
            showMessage("recurring-msg", `Found ${data.detected} recurring pattern${data.detected !== 1 ? 's' : ''}`, "success");
        } else {
            showMessage("recurring-msg", "No new recurring patterns found", "success");
        }
    } catch (err) {
        showMessage("recurring-msg", err.message || "Detection failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Find Recurring";
    }
});

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();

loadRecurring();
