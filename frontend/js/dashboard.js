requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {
        // auth redirect handled by apiGetAuth
    }
})();

// Chart colors palette
const CHART_COLORS = [
    "#4a90d9", "#50c878", "#e8a838", "#e05c5c", "#9b59b6",
    "#1abc9c", "#f39c12", "#3498db", "#e67e22", "#2ecc71",
    "#e74c3c", "#8e44ad", "#16a085", "#d35400", "#27ae60",
];

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

(async () => {
    try {
        const [accountData, assetData] = await Promise.all([
            apiGetAuth("/banking/accounts"),
            apiGetAuth("/assets").catch(() => ({ assets: [] })),
        ]);
        const accounts = (accountData.accounts || []).filter(a => a.balance != null);
        const assets = (assetData.assets || []).filter(a => a.current_value != null);

        if (accounts.length === 0 && assets.length === 0) return;

        // Compute net worth
        let netWorth = 0;
        const items = [];
        for (const acct of accounts) {
            const bal = parseFloat(acct.balance) || 0;
            netWorth += bal;
            items.push({
                name: acct.name,
                institution: acct.institution_name,
                balance: bal,
                id: acct.id,
                href: `/accounts/${acct.id}`,
            });
        }
        for (const asset of assets) {
            const val = parseFloat(asset.current_value) || 0;
            netWorth += val;
            items.push({
                name: asset.name,
                institution: asset.asset_type === "property" ? "Property" : "Automobile",
                balance: val,
                id: null,
                href: "/assets",
            });
        }

        // Sort by balance descending (largest first)
        items.sort((a, b) => Math.abs(b.balance) - Math.abs(a.balance));

        // Display net worth
        const card = document.getElementById("net-worth-card");
        card.style.display = "";
        const valueEl = document.getElementById("net-worth-value");
        valueEl.textContent = formatCurrency(netWorth);
        if (netWorth < 0) valueEl.classList.add("negative");

        // Build horizontal stacked bar chart
        const chartEl = document.getElementById("net-worth-chart");
        const legendEl = document.getElementById("net-worth-legend");

        // Use absolute values for chart sizing
        const totalAbs = items.reduce((s, i) => s + Math.abs(i.balance), 0);
        if (totalAbs === 0) return;

        let chartHtml = "";
        let legendHtml = "";

        items.forEach((item, i) => {
            const color = CHART_COLORS[i % CHART_COLORS.length];
            const pct = (Math.abs(item.balance) / totalAbs) * 100;
            if (pct < 0.5) return; // skip tiny slices

            chartHtml += `<a href="${item.href}" class="bar-segment" style="width:${pct}%;background:${color}" title="${escapeHtml(item.name)}: ${formatCurrency(item.balance)}"></a>`;

            legendHtml += `<a href="${item.href}" class="legend-item">`;
            legendHtml += `<span class="legend-swatch" style="background:${color}"></span>`;
            legendHtml += `<span class="legend-label">${escapeHtml(item.institution)} - ${escapeHtml(item.name)}</span>`;
            legendHtml += `<span class="legend-value">${formatCurrency(item.balance)}</span>`;
            legendHtml += `</a>`;
        });

        chartEl.innerHTML = chartHtml;
        legendEl.innerHTML = legendHtml;
    } catch (err) {
        // silently fail if accounts can't load
    }
})();
