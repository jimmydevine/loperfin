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

async function loadSpending() {
    const tbody = document.getElementById("spending-body");
    const tfoot = document.getElementById("spending-footer");
    const label = document.getElementById("date-range-label");
    const dateFrom = document.getElementById("date-from").value;
    const dateTo = document.getElementById("date-to").value;

    tbody.innerHTML = '<tr><td colspan="4" class="loading-msg">Loading...</td></tr>';
    tfoot.innerHTML = "";
    label.textContent = "";

    const params = new URLSearchParams();
    if (dateFrom) params.set("date_from", dateFrom);
    if (dateTo) params.set("date_to", dateTo);
    const qs = params.toString();

    try {
        const data = await apiGetAuth("/banking/spending" + (qs ? "?" + qs : ""));
        const spending = data.spending || [];

        if (spending.length === 0) {
            tbody.innerHTML = '<tr><td colspan="4" class="loading-msg">No spending data</td></tr>';
            return;
        }

        if (data.date_from && data.date_to) {
            label.textContent = `${data.date_from} to ${data.date_to}`;
        }

        let totalAmount = 0;
        let totalCount = 0;
        let weightedMonthSum = 0;

        tbody.innerHTML = spending.map(row => {
            const num = parseFloat(row.total_amount);
            totalAmount += num;
            totalCount += row.transaction_count;
            const m = row.months || 0;
            const avg = m > 0 ? formatCurrency(num / m) : "—";
            if (m > 0) weightedMonthSum += num / m;
            return `<tr>
                <td>${escapeHtml(formatCategory(row.category))}</td>
                <td class="amount-col">${row.transaction_count}</td>
                <td class="amount-col negative">${formatCurrency(row.total_amount)}</td>
                <td class="amount-col negative">${avg}</td>
            </tr>`;
        }).join("");

        const totalAvg = weightedMonthSum ? formatCurrency(weightedMonthSum) : "—";
        tfoot.innerHTML = `<tr class="spending-total">
            <td><strong>Total</strong></td>
            <td class="amount-col"><strong>${totalCount}</strong></td>
            <td class="amount-col negative"><strong>${formatCurrency(totalAmount)}</strong></td>
            <td class="amount-col negative"><strong>${totalAvg}</strong></td>
        </tr>`;
    } catch (err) {
        tbody.innerHTML = '<tr><td colspan="4" class="loading-msg">Failed to load spending data</td></tr>';
    }
}

document.getElementById("apply-filter-btn").addEventListener("click", loadSpending);

document.getElementById("clear-filter-btn").addEventListener("click", () => {
    document.getElementById("date-from").value = "";
    document.getElementById("date-to").value = "";
    loadSpending();
});

loadSpending();

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();
