requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

function formatCategory(cat) {
    if (!cat) return "";
    const parts = cat.split(":");
    return parts.length > 2 ? parts.slice(1).join(" > ") : (parts[1] || cat);
}

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

let spendingData = [];
let currentBudgets = [];

async function loadBudgets() {
    const tbody = document.getElementById("budget-body");
    const tfoot = document.getElementById("budget-footer");
    const table = document.getElementById("budget-table");
    const noMsg = document.getElementById("no-budgets");

    try {
        const data = await apiGetAuth("/budgets");
        currentBudgets = data.budgets || [];

        if (currentBudgets.length === 0) {
            table.style.display = "none";
            noMsg.style.display = "";
            return;
        }

        table.style.display = "";
        noMsg.style.display = "none";

        let total = 0;
        tbody.innerHTML = currentBudgets.map(b => {
            const amt = parseFloat(b.amount);
            total += amt;
            return `<tr>
                <td>${escapeHtml(formatCategory(b.category))}</td>
                <td class="amount-col">${formatCurrency(amt)}</td>
                <td class="amount-col" style="white-space:nowrap">
                    <button class="btn-icon" onclick="editBudget('${b.id}', ${amt})" title="Edit">&#9998;</button>
                    <button class="btn-icon btn-icon-danger" onclick="deleteBudget('${b.id}')" title="Delete">&times;</button>
                </td>
            </tr>`;
        }).join("");

        tfoot.innerHTML = `<tr class="spending-total">
            <td><strong>Total</strong></td>
            <td class="amount-col"><strong>${formatCurrency(total)}</strong></td>
            <td></td>
        </tr>`;
    } catch (err) {
        table.style.display = "none";
        noMsg.style.display = "";
        noMsg.textContent = "Failed to load budgets.";
    }
}

async function loadCategories() {
    try {
        const data = await apiGetAuth("/banking/spending");
        spendingData = data.spending || [];
    } catch (err) {
        spendingData = [];
    }
    populateCategoryDropdown();
}

function populateCategoryDropdown() {
    const select = document.getElementById("budget-category");
    const budgetedCategories = new Set(currentBudgets.map(b => b.category));

    const available = spendingData.filter(s => !budgetedCategories.has(s.category));

    select.innerHTML = '<option value="">Select a category...</option>';
    for (const s of available) {
        const months = s.months || 0;
        const total = parseFloat(s.total_amount);
        const avg = months > 0 ? Math.abs(total / months) : Math.abs(total);
        const opt = document.createElement("option");
        opt.value = s.category;
        opt.textContent = formatCategory(s.category);
        opt.dataset.avg = avg.toFixed(2);
        select.appendChild(opt);
    }
}

// Show/hide add form
document.getElementById("add-budget-btn").addEventListener("click", () => {
    const form = document.getElementById("add-budget-form");
    const visible = form.style.display !== "none";
    form.style.display = visible ? "none" : "";
    if (!visible) {
        populateCategoryDropdown();
        document.getElementById("budget-amount").value = "";
        document.getElementById("budget-category").value = "";
    }
});

document.getElementById("cancel-budget-btn").addEventListener("click", () => {
    document.getElementById("add-budget-form").style.display = "none";
});

// Auto-fill amount when category selected
document.getElementById("budget-category").addEventListener("change", (e) => {
    const opt = e.target.selectedOptions[0];
    if (opt && opt.dataset.avg) {
        document.getElementById("budget-amount").value = opt.dataset.avg;
    }
});

// Save new budget
document.getElementById("save-budget-btn").addEventListener("click", async () => {
    const category = document.getElementById("budget-category").value;
    const amount = parseFloat(document.getElementById("budget-amount").value);

    if (!category) {
        showMessage("budget-msg", "Please select a category.", "error");
        return;
    }
    if (!amount || amount <= 0) {
        showMessage("budget-msg", "Please enter a valid amount.", "error");
        return;
    }

    try {
        await apiPostAuth("/budgets", { category, amount });
        document.getElementById("add-budget-form").style.display = "none";
        hideMessage("budget-msg");
        await loadBudgets();
        populateCategoryDropdown();
    } catch (err) {
        showMessage("budget-msg", err.message || "Failed to save budget.", "error");
    }
});

// Edit budget (inline prompt)
window.editBudget = async function(id, currentAmount) {
    const newAmount = prompt("Enter new monthly budget amount:", currentAmount.toFixed(2));
    if (newAmount === null) return;
    const parsed = parseFloat(newAmount);
    if (isNaN(parsed) || parsed <= 0) {
        showMessage("budget-msg", "Invalid amount.", "error");
        return;
    }
    try {
        await apiPutAuth(`/budgets/${id}`, { amount: parsed });
        hideMessage("budget-msg");
        await loadBudgets();
    } catch (err) {
        showMessage("budget-msg", err.message || "Failed to update budget.", "error");
    }
};

// Delete budget
window.deleteBudget = async function(id) {
    if (!confirm("Delete this budget?")) return;
    try {
        await apiDeleteAuth(`/budgets/${id}`);
        hideMessage("budget-msg");
        await loadBudgets();
        populateCategoryDropdown();
    } catch (err) {
        showMessage("budget-msg", err.message || "Failed to delete budget.", "error");
    }
};

// Initialize
(async () => {
    await loadBudgets();
    await loadCategories();
})();

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();
