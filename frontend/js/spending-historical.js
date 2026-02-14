requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

const MONTH_NAMES = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
const MONTH_NAMES_FULL = ["January","February","March","April","May","June","July","August","September","October","November","December"];

function formatCurrencyShort(amount) {
    const abs = Math.abs(amount);
    if (abs >= 1000) return (amount < 0 ? "-" : "") + "$" + (abs / 1000).toFixed(1) + "k";
    return "$" + Math.round(amount);
}

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

function renderBarChart(container, data, opts) {
    const { title, barRenderer, tooltipRenderer } = opts;
    const months = data.map(d => {
        const [y, m] = d.month.split("-");
        return MONTH_NAMES[parseInt(m, 10) - 1] + " '" + y.slice(2);
    });

    const values = barRenderer(data);
    const maxVal = Math.max(...values.map(v => Math.max(v.pos, 0)), 1);
    const minVal = Math.min(...values.map(v => Math.min(v.neg, 0)), -1);
    const range = maxVal - minVal;

    const svgW = 700;
    const svgH = 220;
    const padL = 60;
    const padR = 10;
    const padT = 30;
    const padB = 40;
    const chartW = svgW - padL - padR;
    const chartH = svgH - padT - padB;
    const barW = chartW / data.length;
    const barPad = barW * 0.2;

    const yScale = (v) => padT + chartH * (1 - (v - minVal) / range);
    const zeroY = yScale(0);

    let svg = `<svg viewBox="0 0 ${svgW} ${svgH}" class="history-chart">`;

    svg += `<text x="${padL}" y="18" class="chart-title">${title}</text>`;

    const ticks = 5;
    for (let i = 0; i <= ticks; i++) {
        const val = minVal + (range * i / ticks);
        const y = yScale(val);
        svg += `<line x1="${padL}" y1="${y}" x2="${svgW - padR}" y2="${y}" class="chart-grid"/>`;
        svg += `<text x="${padL - 6}" y="${y + 4}" class="chart-y-label">${formatCurrencyShort(val)}</text>`;
    }

    svg += `<line x1="${padL}" y1="${zeroY}" x2="${svgW - padR}" y2="${zeroY}" class="chart-zero"/>`;

    values.forEach((v, i) => {
        const x = padL + i * barW + barPad;
        const w = barW - barPad * 2;
        const monthKey = data[i].month;
        const href = `/spending/historical?month=${monthKey}`;

        svg += `<a href="${href}" class="chart-bar-link">`;
        if (tooltipRenderer) {
            svg += `<title>${months[i]}\n${tooltipRenderer(data[i])}</title>`;
        }

        // Invisible hit area for the full column
        svg += `<rect x="${padL + i * barW}" y="${padT}" width="${barW}" height="${chartH}" fill="transparent" style="cursor:pointer"/>`;

        if (v.pos > 0) {
            const y = yScale(v.pos);
            const h = zeroY - y;
            svg += `<rect x="${x}" y="${y}" width="${w}" height="${h}" class="bar-positive"/>`;
        }
        if (v.neg < 0) {
            const y = zeroY;
            const h = yScale(v.neg) - zeroY;
            svg += `<rect x="${x}" y="${y}" width="${w}" height="${h}" class="bar-negative"/>`;
        }

        const labelX = padL + i * barW + barW / 2;
        svg += `<text x="${labelX}" y="${svgH - 8}" class="chart-x-label" style="cursor:pointer">${months[i]}</text>`;

        svg += `</a>`;
    });

    svg += `</svg>`;
    container.innerHTML += svg;
}

function adjacentMonth(monthKey, delta) {
    const [y, m] = monthKey.split("-").map(Number);
    const d = new Date(y, m - 1 + delta, 1);
    return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0");
}

function lastDayOfMonth(year, month) {
    return new Date(year, month, 0).getDate();
}

async function renderMonthDetail(container, monthKey, historyKeys) {
    const [y, m] = monthKey.split("-").map(Number);
    const monthLabel = MONTH_NAMES_FULL[m - 1] + " " + y;
    const dateFrom = `${y}-${String(m).padStart(2, "0")}-01`;
    const dateTo = `${y}-${String(m).padStart(2, "0")}-${lastDayOfMonth(y, m)}`;

    const prevKey = adjacentMonth(monthKey, -1);
    const nextKey = adjacentMonth(monthKey, 1);
    const hasPrev = historyKeys.includes(prevKey);
    const hasNext = historyKeys.includes(nextKey);

    let html = `<div class="projected-nav">`;
    html += `<a href="/spending/historical">&larr; Back to charts</a>`;
    html += `<span class="projected-nav-months">`;
    if (hasPrev) {
        const [py, pm] = prevKey.split("-").map(Number);
        html += `<a href="/spending/historical?month=${prevKey}">&laquo; ${MONTH_NAMES[pm - 1]} ${py}</a>`;
    }
    if (hasNext) {
        const [ny, nm] = nextKey.split("-").map(Number);
        html += `<a href="/spending/historical?month=${nextKey}">${MONTH_NAMES[nm - 1]} ${ny} &raquo;</a>`;
    }
    html += `</span></div>`;

    // Fetch actual transactions for this month
    try {
        const data = await apiGetAuth(`/banking/transactions?date_from=${dateFrom}&date_to=${dateTo}&limit=500&sort=posted_at&order=asc`);
        const txns = data.transactions || [];

        let totalIncome = 0;
        let totalExpenses = 0;
        for (const t of txns) {
            const amt = parseFloat(t.amount);
            if (amt >= 0) totalIncome += amt;
            else totalExpenses += amt;
        }

        html += `<div class="projected-summary">`;
        html += `<span class="positive">${formatCurrency(totalIncome)} income</span>`;
        html += `<span class="negative">${formatCurrency(totalExpenses)} expenses</span>`;
        html += `<span>Net: ${formatCurrency(totalIncome + totalExpenses)}</span>`;
        html += `</div>`;

        if (txns.length === 0) {
            html += '<div class="loading-msg">No transactions for this month</div>';
            container.innerHTML = html;
            return;
        }

        html += `<table class="transaction-table">`;
        html += `<thead><tr>
            <th>Date</th>
            <th>Description</th>
            <th>Category</th>
            <th class="amount-col">Amount</th>
        </tr></thead><tbody>`;

        for (const t of txns) {
            const amt = parseFloat(t.amount);
            const display = t.payee && t.payee.trim() ? escapeHtml(t.payee) : escapeHtml(t.description);
            const amountClass = amt < 0 ? "negative" : "positive";
            const category = t.category ? escapeHtml(t.category) : "";
            html += `<tr>
                <td class="txn-date">${escapeHtml(t.posted_at)}</td>
                <td>${display}</td>
                <td>${category}</td>
                <td class="amount-col ${amountClass}">${formatCurrency(amt)}</td>
            </tr>`;
        }

        html += `</tbody>`;
        html += `<tfoot><tr class="spending-total">
            <td colspan="3"><strong>Total</strong></td>
            <td class="amount-col"><strong>${formatCurrency(totalIncome + totalExpenses)}</strong></td>
        </tr></tfoot>`;
        html += `</table>`;

        container.innerHTML = html;
    } catch (err) {
        html += '<div class="loading-msg">Failed to load transactions</div>';
        container.innerHTML = html;
    }

    document.querySelector("h2").textContent = `Historical - ${monthLabel}`;
}

// Load and render
(async () => {
    const container = document.getElementById("history-charts");
    try {
        const data = await apiGetAuth("/banking/spending/history");
        const history = data.history || [];

        const params = new URLSearchParams(window.location.search);
        const month = params.get("month");

        const historyKeys = history.map(h => h.month);

        if (month && /^\d{4}-\d{2}$/.test(month)) {
            renderMonthDetail(container, month, historyKeys);
        } else {
            if (history.length === 0) {
                container.innerHTML = '<div class="loading-msg">No historical data</div>';
                return;
            }

            container.innerHTML = "";

            renderBarChart(container, history, {
                title: "Income & Expenses",
                barRenderer: (data) => data.map(d => ({
                    pos: parseFloat(d.income),
                    neg: parseFloat(d.expenses),
                })),
                tooltipRenderer: (d) => `Income: ${formatCurrency(parseFloat(d.income))}\nExpenses: ${formatCurrency(parseFloat(d.expenses))}`,
            });

            renderBarChart(container, history, {
                title: "Net",
                barRenderer: (data) => data.map(d => {
                    const net = parseFloat(d.income) + parseFloat(d.expenses);
                    return { pos: Math.max(net, 0), neg: Math.min(net, 0) };
                }),
                tooltipRenderer: (d) => `Net: ${formatCurrency(parseFloat(d.income) + parseFloat(d.expenses))}`,
            });
        }
    } catch (err) {
        container.innerHTML = '<div class="loading-msg">Failed to load history</div>';
    }
})();

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();
