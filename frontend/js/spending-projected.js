requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

const MONTH_NAMES = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
const MONTH_NAMES_FULL = ["January","February","March","April","May","June","July","August","September","October","November","December"];

const FREQ_DAYS = {
    "Weekly": 7,
    "Biweekly": 14,
    "Monthly": 30,
    "Quarterly": 90,
    "Semi-Annual": 180,
    "Annual": 365,
};

// Parse "YYYY-MM-DD" as local date (avoids UTC timezone shift)
function parseDate(str) {
    const [y, m, d] = str.split("-").map(Number);
    return new Date(y, m - 1, d);
}

// Advance a date by one frequency period using calendar arithmetic
function advanceByFrequency(date, frequency) {
    const next = new Date(date);
    switch (frequency) {
        case "Weekly":
            next.setDate(next.getDate() + 7);
            break;
        case "Biweekly":
            next.setDate(next.getDate() + 14);
            break;
        case "Monthly":
            next.setMonth(next.getMonth() + 1);
            break;
        case "Quarterly":
            next.setMonth(next.getMonth() + 3);
            break;
        case "Semi-Annual":
            next.setMonth(next.getMonth() + 6);
            break;
        case "Annual":
            next.setFullYear(next.getFullYear() + 1);
            break;
    }
    return next;
}

function isStale(item) {
    const interval = FREQ_DAYS[item.frequency];
    if (!interval || !item.last_seen) return false;
    const lastSeen = parseDate(item.last_seen);
    const daysSince = (Date.now() - lastSeen.getTime()) / (1000 * 60 * 60 * 24);
    return daysSince > interval * 2;
}

function formatCurrencyShort(amount) {
    const abs = Math.abs(amount);
    if (abs >= 1000) return (amount < 0 ? "-" : "") + "$" + (abs / 1000).toFixed(1) + "k";
    return "$" + Math.round(amount);
}

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

function formatDateStr(d) {
    return d.getFullYear() + "-" +
        String(d.getMonth() + 1).padStart(2, "0") + "-" +
        String(d.getDate()).padStart(2, "0");
}

function formatCategory(cat) {
    if (!cat) return "";
    const parts = cat.split(":");
    return parts.length > 2 ? parts.slice(1).join(" > ") : (parts[1] || cat);
}

// Build detailed projections for a specific month
function buildDetailedProjection(recurring, targetMonth, budgets) {
    const active = recurring.filter(r => !isStale(r));
    const [targetY, targetM] = targetMonth.split("-").map(Number);
    const monthStart = new Date(targetY, targetM - 1, 1);
    const monthEnd = new Date(targetY, targetM, 1);

    const transactions = [];

    for (const item of active) {
        if (!item.last_seen || !FREQ_DAYS[item.frequency]) continue;

        const amount = parseFloat(item.avg_amount);
        let next = parseDate(item.last_seen);

        while (next < monthStart) {
            next = advanceByFrequency(next, item.frequency);
        }

        while (next < monthEnd) {
            transactions.push({
                description: item.description,
                payee: item.payee,
                amount: amount,
                date: formatDateStr(next),
                frequency: item.frequency,
            });
            next = advanceByFrequency(next, item.frequency);
        }
    }

    // Add budget items as monthly entries (1st of the month)
    for (const b of budgets) {
        const amt = -Math.abs(parseFloat(b.amount));
        transactions.push({
            description: formatCategory(b.category),
            payee: "",
            amount: amt,
            date: formatDateStr(monthStart),
            frequency: "Budget",
            category: b.category,
        });
    }

    transactions.sort((a, b) => a.date.localeCompare(b.date));
    return transactions;
}

// Build summary projections for charts
function buildProjection(recurring, budgets) {
    const active = recurring.filter(r => !isStale(r));
    const today = new Date();
    const months = 12;

    const monthKeys = [];
    for (let i = 0; i < months; i++) {
        const d = new Date(today.getFullYear(), today.getMonth() + i, 1);
        const key = d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0");
        monthKeys.push(key);
    }

    const projection = {};
    for (const key of monthKeys) {
        projection[key] = { income: 0, expenses: 0 };
    }

    const currentMonthStart = new Date(today.getFullYear(), today.getMonth(), 1);
    const end = new Date(today.getFullYear(), today.getMonth() + months, 1);

    for (const item of active) {
        if (!item.last_seen || !FREQ_DAYS[item.frequency]) continue;

        const amount = parseFloat(item.avg_amount);
        let next = parseDate(item.last_seen);

        while (next < currentMonthStart) {
            next = advanceByFrequency(next, item.frequency);
        }

        while (next < end) {
            const key = next.getFullYear() + "-" + String(next.getMonth() + 1).padStart(2, "0");
            if (projection[key]) {
                if (amount >= 0) {
                    projection[key].income += amount;
                } else {
                    projection[key].expenses += amount;
                }
            }
            next = advanceByFrequency(next, item.frequency);
        }
    }

    // Add budget amounts as monthly expenses
    const budgetTotal = budgets.reduce((sum, b) => sum + Math.abs(parseFloat(b.amount)), 0);
    for (const key of monthKeys) {
        projection[key].expenses -= budgetTotal;
    }

    return monthKeys.map(key => ({
        month: key,
        income: projection[key].income,
        expenses: projection[key].expenses,
    }));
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
        const href = `/spending/projected?month=${monthKey}`;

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

function getProjectionMonthKeys() {
    const today = new Date();
    const keys = [];
    for (let i = 0; i < 12; i++) {
        const d = new Date(today.getFullYear(), today.getMonth() + i, 1);
        keys.push(d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0"));
    }
    return keys;
}

function adjacentMonth(monthKey, delta) {
    const [y, m] = monthKey.split("-").map(Number);
    const d = new Date(y, m - 1 + delta, 1);
    return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0");
}

async function renderMonthDetail(container, recurring, monthKey, budgets) {
    const [y, m] = monthKey.split("-").map(Number);
    const monthLabel = MONTH_NAMES_FULL[m - 1] + " " + y;
    const txns = buildDetailedProjection(recurring, monthKey, budgets);
    const validKeys = getProjectionMonthKeys();

    // Check if we can show actuals (current month or earlier)
    const now = new Date();
    const currentKey = now.getFullYear() + "-" + String(now.getMonth() + 1).padStart(2, "0");
    const showActuals = monthKey <= currentKey;

    // Fetch actual transactions for matching
    let actualsByPayee = {};
    let actualsByCategory = {};
    let actualTotalIncome = 0;
    let actualTotalExpenses = 0;

    if (showActuals) {
        const dateFrom = `${y}-${String(m).padStart(2, "0")}-01`;
        const lastDay = new Date(y, m, 0).getDate();
        const dateTo = `${y}-${String(m).padStart(2, "0")}-${String(lastDay).padStart(2, "0")}`;
        try {
            const data = await apiGetAuth(`/banking/transactions?date_from=${dateFrom}&date_to=${dateTo}&limit=500&sort=posted_at&order=asc`);
            const actuals = data.transactions || [];
            for (const t of actuals) {
                const amt = parseFloat(t.amount);
                // Skip credit card payment categories for totals
                if (t.category === "Expenses:Credit Card Payment" || t.category === "Income:Credit Card Payment") continue;
                if (amt >= 0) actualTotalIncome += amt;
                else actualTotalExpenses += amt;
                const payee = (t.payee || t.description || "").trim().toLowerCase();
                if (payee) {
                    if (!actualsByPayee[payee]) actualsByPayee[payee] = [];
                    actualsByPayee[payee].push(amt);
                }
                if (t.category) {
                    if (!actualsByCategory[t.category]) actualsByCategory[t.category] = 0;
                    actualsByCategory[t.category] += amt;
                }
            }
        } catch (err) {
            // Non-fatal
        }
    }

    // Match actuals to projected items
    if (showActuals) {
        for (const t of txns) {
            if (t.frequency === "Budget" && t.category) {
                // Budget: show total actual for that category
                t.actual = actualsByCategory[t.category] != null ? actualsByCategory[t.category] : null;
            } else {
                // Recurring: pop next matching actual by payee
                const key = (t.payee || t.description || "").trim().toLowerCase();
                const list = actualsByPayee[key];
                if (list && list.length > 0) {
                    t.actual = list.shift();
                }
            }
        }
    }

    let totalIncome = 0;
    let totalExpenses = 0;
    for (const t of txns) {
        if (t.amount >= 0) totalIncome += t.amount;
        else totalExpenses += t.amount;
    }

    const prevKey = adjacentMonth(monthKey, -1);
    const nextKey = adjacentMonth(monthKey, 1);
    const hasPrev = validKeys.includes(prevKey);
    const hasNext = validKeys.includes(nextKey);

    let html = `<div class="projected-nav">`;
    html += `<a href="/spending/projected">&larr; Back to charts</a>`;
    html += `<span class="projected-nav-months">`;
    if (hasPrev) {
        const [py, pm] = prevKey.split("-").map(Number);
        html += `<a href="/spending/projected?month=${prevKey}">&laquo; ${MONTH_NAMES[pm - 1]} ${py}</a>`;
    }
    if (hasNext) {
        const [ny, nm] = nextKey.split("-").map(Number);
        html += `<a href="/spending/projected?month=${nextKey}">${MONTH_NAMES[nm - 1]} ${ny} &raquo;</a>`;
    }
    html += `</span></div>`;

    html += `<div class="projected-summary">`;
    html += `<span class="positive">${formatCurrency(totalIncome)} income</span>`;
    html += `<span class="negative">${formatCurrency(totalExpenses)} expenses</span>`;
    html += `<span>Net: ${formatCurrency(totalIncome + totalExpenses)}</span>`;
    if (showActuals) {
        html += `</div><div class="projected-summary" style="margin-top:4px; font-size:0.9rem; opacity:0.8">`;
        html += `<span class="positive">${formatCurrency(actualTotalIncome)} actual income</span>`;
        html += `<span class="negative">${formatCurrency(actualTotalExpenses)} actual expenses</span>`;
        html += `<span>Actual net: ${formatCurrency(actualTotalIncome + actualTotalExpenses)}</span>`;
    }
    html += `</div>`;

    if (txns.length === 0) {
        html += '<div class="loading-msg">No projected transactions for this month</div>';
        container.innerHTML = html;
        return;
    }

    const colSpan = 3;
    html += `<table class="transaction-table">`;
    html += `<thead><tr>
        <th>Date</th>
        <th>Description</th>
        <th>Frequency</th>
        <th class="amount-col">Projected</th>`;
    if (showActuals) html += `<th class="amount-col">Actual</th>`;
    html += `</tr></thead><tbody>`;

    for (const t of txns) {
        const display = t.payee && t.payee.trim() ? escapeHtml(t.payee) : escapeHtml(t.description);
        const amountClass = t.amount < 0 ? "negative" : "positive";
        html += `<tr>
            <td class="txn-date">${t.date}</td>
            <td>${display}</td>
            <td>${escapeHtml(t.frequency)}</td>
            <td class="amount-col ${amountClass}">${formatCurrency(t.amount)}</td>`;
        if (showActuals) {
            if (t.actual != null) {
                const actClass = t.actual < 0 ? "negative" : "positive";
                html += `<td class="amount-col ${actClass}">${formatCurrency(t.actual)}</td>`;
            } else {
                html += `<td class="amount-col" style="opacity:0.4">&mdash;</td>`;
            }
        }
        html += `</tr>`;
    }

    html += `</tbody>`;
    html += `<tfoot><tr class="spending-total">
        <td colspan="${colSpan}"><strong>Total</strong></td>
        <td class="amount-col"><strong>${formatCurrency(totalIncome + totalExpenses)}</strong></td>`;
    if (showActuals) {
        html += `<td class="amount-col"><strong>${formatCurrency(actualTotalIncome + actualTotalExpenses)}</strong></td>`;
    }
    html += `</tr></tfoot>`;
    html += `</table>`;

    container.innerHTML = html;

    // Update page title
    document.querySelector("h2").textContent = `Projected - ${monthLabel}`;
}

// Load and render
(async () => {
    const container = document.getElementById("projected-charts");
    try {
        const [recurringData, budgetData] = await Promise.all([
            apiGetAuth("/banking/recurring"),
            apiGetAuth("/budgets"),
        ]);
        const recurring = recurringData.recurring || [];
        const budgets = budgetData.budgets || [];

        const params = new URLSearchParams(window.location.search);
        const month = params.get("month");

        if (month && /^\d{4}-\d{2}$/.test(month)) {
            await renderMonthDetail(container, recurring, month, budgets);
        } else {
            const projection = buildProjection(recurring, budgets);

            if (projection.length === 0) {
                container.innerHTML = '<div class="loading-msg">No recurring data to project</div>';
                return;
            }

            container.innerHTML = "";

            renderBarChart(container, projection, {
                title: "Projected Income & Expenses",
                barRenderer: (data) => data.map(d => ({
                    pos: d.income,
                    neg: d.expenses,
                })),
                tooltipRenderer: (d) => `Income: ${formatCurrency(d.income)}\nExpenses: ${formatCurrency(d.expenses)}`,
            });

            renderBarChart(container, projection, {
                title: "Projected Net",
                barRenderer: (data) => data.map(d => {
                    const net = d.income + d.expenses;
                    return { pos: Math.max(net, 0), neg: Math.min(net, 0) };
                }),
                tooltipRenderer: (d) => `Net: ${formatCurrency(d.income + d.expenses)}`,
            });
        }
    } catch (err) {
        container.innerHTML = '<div class="loading-msg">Failed to load recurring data</div>';
    }
})();

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();
