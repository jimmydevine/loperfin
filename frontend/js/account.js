requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

const accountId = window.location.pathname.split("/accounts/")[1];
let currentOffset = 0;
const pageSize = 100;
let sortCol = "posted_at";
let sortOrder = "desc";
let allCategories = [];
let filterCategory = "";
let filterDateFrom = "";
let filterDateTo = "";
let filterSearch = "";
let searchTimer = null;

// Load categories once
(async () => {
    try {
        const data = await apiGetAuth("/banking/categories");
        allCategories = data.categories || [];
        const sel = document.getElementById("filter-category");
        const groups = {};
        for (const cat of allCategories) {
            const prefix = cat.split(":")[0];
            if (!groups[prefix]) {
                groups[prefix] = document.createElement("optgroup");
                groups[prefix].label = prefix;
                sel.appendChild(groups[prefix]);
            }
            const opt = document.createElement("option");
            opt.value = cat;
            opt.textContent = formatCategory(cat);
            groups[prefix].appendChild(opt);
        }
    } catch (err) {}
})();

function updateClearButton() {
    document.getElementById("clear-filters").style.display =
        (filterCategory || filterDateFrom || filterDateTo || filterSearch) ? "" : "none";
}

document.getElementById("filter-category").addEventListener("change", (e) => {
    filterCategory = e.target.value;
    currentOffset = 0;
    updateClearButton();
    loadTransactions();
});
document.getElementById("filter-date-from").addEventListener("change", (e) => {
    filterDateFrom = e.target.value;
    currentOffset = 0;
    updateClearButton();
    loadTransactions();
});
document.getElementById("filter-date-to").addEventListener("change", (e) => {
    filterDateTo = e.target.value;
    currentOffset = 0;
    updateClearButton();
    loadTransactions();
});
document.getElementById("filter-search").addEventListener("input", (e) => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => {
        filterSearch = e.target.value;
        currentOffset = 0;
        updateClearButton();
        loadTransactions();
    }, 300);
});
document.getElementById("clear-filters").addEventListener("click", () => {
    filterCategory = "";
    filterDateFrom = "";
    filterDateTo = "";
    filterSearch = "";
    document.getElementById("filter-category").value = "";
    document.getElementById("filter-date-from").value = "";
    document.getElementById("filter-date-to").value = "";
    document.getElementById("filter-search").value = "";
    currentOffset = 0;
    updateClearButton();
    loadTransactions();
});

function formatCategory(cat) {
    if (!cat) return "";
    const parts = cat.split(":");
    return parts.length > 2 ? parts.slice(1).join(" > ") : (parts[1] || cat);
}

function buildCategoryOptions(selected, amount) {
    const prefix = amount > 0 ? "Income:" : amount < 0 ? "Expenses:" : null;
    let html = '<option value="">--</option>';
    for (const cat of allCategories) {
        if (prefix && !cat.startsWith(prefix)) continue;
        const sel = cat === selected ? " selected" : "";
        html += `<option value="${escapeHtml(cat)}"${sel}>${escapeHtml(formatCategory(cat))}</option>`;
    }
    return html;
}

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

async function loadTransactions() {
    const tbody = document.getElementById("transaction-body");
    try {
        let url = `/banking/accounts/${accountId}/transactions?limit=${pageSize}&offset=${currentOffset}&sort=${sortCol}&order=${sortOrder}`;
        if (filterCategory) url += `&category=${encodeURIComponent(filterCategory)}`;
        if (filterDateFrom) url += `&date_from=${filterDateFrom}`;
        if (filterDateTo) url += `&date_to=${filterDateTo}`;
        if (filterSearch) url += `&search=${encodeURIComponent(filterSearch)}`;
        const data = await apiGetAuth(url);

        if (!data.transactions || data.transactions.length === 0) {
            tbody.innerHTML = '<tr><td colspan="6" class="loading-msg">No transactions</td></tr>';
            document.getElementById("pagination").innerHTML = "";
            return;
        }

        tbody.innerHTML = data.transactions.map(txn => {
            const num = parseFloat(txn.amount);
            const amountClass = num < 0 ? "negative" : "positive";
            return `<tr>
                <td class="txn-date">${txn.posted_at || ""}</td>
                <td>${escapeHtml(txn.description)}</td>
                <td>${escapeHtml(txn.payee || "")}</td>
                <td class="category-col"><select class="category-select" data-id="${txn.id}">${buildCategoryOptions(txn.category, num)}</select></td>
                <td class="amount-col ${amountClass}">${formatCurrency(txn.amount)}</td>
                <td class="action-col"><button class="btn-delete-txn" data-id="${txn.id}" title="Delete">&times;</button></td>
            </tr>`;
        }).join("");

        tbody.querySelectorAll(".category-select").forEach(sel => {
            sel.addEventListener("change", async () => {
                try {
                    await apiPutAuth(`/banking/transactions/${sel.dataset.id}/category`, { category: sel.value });
                } catch (err) {
                    alert(err.message || "Failed to update category");
                }
            });
        });

        tbody.querySelectorAll(".btn-delete-txn").forEach(btn => {
            btn.addEventListener("click", async () => {
                if (!confirm("Delete this transaction?")) return;
                try {
                    await apiDeleteAuth(`/banking/transactions/${btn.dataset.id}`);
                    loadTransactions();
                } catch (err) {
                    alert(err.message || "Failed to delete");
                }
            });
        });

        renderPagination(data.total, data.offset, data.limit);
    } catch (err) {
        tbody.innerHTML = '<tr><td colspan="6" class="loading-msg">Failed to load transactions</td></tr>';
    }
}

function renderPagination(total, offset, limit) {
    const paginationEl = document.getElementById("pagination");
    if (total <= limit) {
        paginationEl.innerHTML = `<span class="pagination-info">${total} transaction${total !== 1 ? 's' : ''}</span>`;
        return;
    }

    const currentPage = Math.floor(offset / limit) + 1;
    const totalPages = Math.ceil(total / limit);

    let html = '<span class="pagination-info">' + total + ' transactions</span>';
    html += '<span class="pagination-controls">';

    if (currentPage > 1) {
        html += `<button class="btn-page" data-offset="${(currentPage - 2) * limit}">&laquo; Prev</button>`;
    }

    html += `<span class="page-num">Page ${currentPage} of ${totalPages}</span>`;

    if (currentPage < totalPages) {
        html += `<button class="btn-page" data-offset="${currentPage * limit}">Next &raquo;</button>`;
    }

    html += '</span>';
    paginationEl.innerHTML = html;

    paginationEl.querySelectorAll(".btn-page").forEach(btn => {
        btn.addEventListener("click", () => {
            currentOffset = parseInt(btn.dataset.offset);
            loadTransactions();
        });
    });
}

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();

// Load account info for title and last synced
(async () => {
    try {
        const data = await apiGetAuth("/banking/accounts");
        const acct = (data.accounts || []).find(a => a.id === accountId);
        if (acct) {
            document.getElementById("account-title").textContent =
                `${acct.institution_name} - ${acct.name}`;
            if (acct.balance != null) {
                document.getElementById("account-balance").textContent =
                    `Balance: ${formatCurrency(acct.balance)}`;
            }
            if (acct.last_synced_at) {
                const d = new Date(acct.last_synced_at + "Z");
                document.getElementById("last-synced").textContent =
                    `Last synced: ${d.toLocaleString()}`;
            } else {
                document.getElementById("last-synced").textContent = "Never synced";
            }
        }
    } catch (err) {}
})();

// Column sorting
function updateSortArrows() {
    document.querySelectorAll(".transaction-table th.sortable").forEach(th => {
        const arrow = th.querySelector(".sort-arrow");
        if (th.dataset.sort === sortCol) {
            th.classList.add("active");
            arrow.innerHTML = sortOrder === "asc" ? "&#9650;" : "&#9660;";
        } else {
            th.classList.remove("active");
            arrow.innerHTML = "";
        }
    });
}

document.querySelectorAll(".transaction-table th.sortable").forEach(th => {
    th.addEventListener("click", () => {
        const col = th.dataset.sort;
        if (col === sortCol) {
            sortOrder = sortOrder === "desc" ? "asc" : "desc";
        } else {
            sortCol = col;
            sortOrder = col === "posted_at" ? "desc" : "asc";
        }
        currentOffset = 0;
        updateSortArrows();
        loadTransactions();
    });
});

loadTransactions();

// ---- CSV Import ----

let csvRows = [];
let csvMapping = { posted_at: -1, description: -1, amount: -1, payee: -1, memo: -1, category: -1 };

function parseCSV(text) {
    const rows = [];
    let current = [];
    let field = "";
    let inQuotes = false;

    for (let i = 0; i < text.length; i++) {
        const ch = text[i];
        if (inQuotes) {
            if (ch === '"') {
                if (i + 1 < text.length && text[i + 1] === '"') {
                    field += '"';
                    i++;
                } else {
                    inQuotes = false;
                }
            } else {
                field += ch;
            }
        } else {
            if (ch === '"') {
                inQuotes = true;
            } else if (ch === ',') {
                current.push(field.trim());
                field = "";
            } else if (ch === '\n' || ch === '\r') {
                if (ch === '\r' && i + 1 < text.length && text[i + 1] === '\n') i++;
                current.push(field.trim());
                if (current.some(f => f !== "")) rows.push(current);
                current = [];
                field = "";
            } else {
                field += ch;
            }
        }
    }
    current.push(field.trim());
    if (current.some(f => f !== "")) rows.push(current);
    return rows;
}

function detectHeader(row) {
    const keywords = ["date", "description", "amount", "payee", "memo", "debit", "credit",
        "posted", "transaction", "details", "narrative", "merchant", "balance", "reference", "check"];
    const lower = row.map(f => f.toLowerCase());
    const matches = lower.filter(f => keywords.some(w => f.includes(w)));
    return matches.length >= 2;
}

function autoMapByHeaders(headers) {
    const m = { posted_at: -1, description: -1, amount: -1, payee: -1, memo: -1 };
    for (let i = 0; i < headers.length; i++) {
        const h = headers[i].toLowerCase();
        if (m.posted_at === -1 && (h.includes("date") || h.includes("posted"))) {
            m.posted_at = i;
        } else if (m.amount === -1 && (h.includes("amount") || h.includes("amt"))) {
            m.amount = i;
        } else if (m.description === -1 && (h.includes("description") || h.includes("desc") || h.includes("details") || h.includes("narrative"))) {
            m.description = i;
        } else if (m.payee === -1 && (h.includes("payee") || h.includes("merchant") || h.includes("vendor"))) {
            m.payee = i;
        } else if (m.memo === -1 && (h.includes("memo") || h.includes("note") || h.includes("reference"))) {
            m.memo = i;
        }
    }
    return m;
}

function autoMapByContent(rows) {
    const m = { posted_at: -1, description: -1, amount: -1, payee: -1, memo: -1 };
    if (rows.length === 0) return m;
    const numCols = rows[0].length;
    const sample = rows.slice(0, Math.min(5, rows.length));

    for (let i = 0; i < numCols; i++) {
        const vals = sample.map(r => (r[i] || "").trim()).filter(v => v);
        if (vals.length === 0) continue;
        if (m.posted_at === -1 && vals.every(v => /\d{1,4}[\/-]\d{1,2}[\/-]\d{1,4}/.test(v))) {
            m.posted_at = i;
        } else if (m.amount === -1 && vals.every(v => /^[(\-$]?\$?\d/.test(v.replace(/[,\s]/g, "")))) {
            m.amount = i;
        }
    }
    for (let i = 0; i < numCols; i++) {
        if (i !== m.posted_at && i !== m.amount && m.description === -1) {
            m.description = i;
            break;
        }
    }
    return m;
}

function parseAmount(str) {
    if (!str) return 0;
    let s = str.replace(/[\$,\s]/g, "");
    let neg = false;
    if (s.startsWith("(") && s.endsWith(")")) {
        s = s.slice(1, -1);
        neg = true;
    }
    let num = parseFloat(s);
    if (isNaN(num)) return 0;
    if (neg) num = -num;
    return num;
}

function parseDateStr(str) {
    if (!str) return null;
    // YYYY-MM-DD
    if (/^\d{4}-\d{2}-\d{2}$/.test(str)) return str;
    // MM/DD/YYYY or MM-DD-YYYY
    const m1 = str.match(/^(\d{1,2})[\/\-](\d{1,2})[\/\-](\d{4})$/);
    if (m1) return `${m1[3]}-${m1[1].padStart(2,"0")}-${m1[2].padStart(2,"0")}`;
    // M/D/YY
    const m2 = str.match(/^(\d{1,2})[\/\-](\d{1,2})[\/\-](\d{2})$/);
    if (m2) {
        const y = parseInt(m2[3]) > 50 ? "19" + m2[3] : "20" + m2[3];
        return `${y}-${m2[1].padStart(2,"0")}-${m2[2].padStart(2,"0")}`;
    }
    return null;
}

function getColumnNames() {
    const hasHeader = document.getElementById("has-header").checked;
    if (hasHeader && csvRows.length > 0) {
        return csvRows[0].map((h, i) => h || `Column ${i + 1}`);
    }
    if (csvRows.length > 0) {
        return csvRows[0].map((_, i) => `Column ${i + 1}`);
    }
    return [];
}

function getDataRows() {
    return document.getElementById("has-header").checked ? csvRows.slice(1) : csvRows;
}

function buildMappingUI() {
    const names = getColumnNames();
    const fields = [
        { key: "posted_at", label: "Date", required: true },
        { key: "description", label: "Description", required: true },
        { key: "amount", label: "Amount", required: true },
        { key: "payee", label: "Payee", required: false },
        { key: "memo", label: "Memo", required: false },
    ];

    const container = document.getElementById("mapping-fields");
    container.innerHTML = fields.map(f => {
        let options = f.required ? "" : '<option value="-1">-- Not Mapped --</option>';
        names.forEach((name, i) => {
            const sel = csvMapping[f.key] === i ? " selected" : "";
            options += `<option value="${i}"${sel}>${escapeHtml(name)}</option>`;
        });
        if (f.required && csvMapping[f.key] === -1) {
            options = '<option value="-1">-- Select --</option>' + options;
        }
        const req = f.required ? ' <span style="color:var(--danger)">*</span>' : "";
        return `<div class="mapping-row">
            <label>${f.label}${req}</label>
            <select class="mapping-select" data-field="${f.key}">${options}</select>
        </div>`;
    }).join("");

    container.querySelectorAll(".mapping-select").forEach(sel => {
        sel.addEventListener("change", () => {
            csvMapping[sel.dataset.field] = parseInt(sel.value);
            renderPreview();
        });
    });
}

function renderPreview() {
    const dataRows = getDataRows();
    const previewRows = dataRows.slice(0, 5);
    const negate = document.getElementById("negate-amounts").checked;

    document.getElementById("preview-head").innerHTML =
        "<tr><th>Date</th><th>Description</th><th>Payee</th><th>Memo</th><th class=\"amount-col\">Amount</th></tr>";

    const bodyEl = document.getElementById("preview-body");
    if (previewRows.length === 0) {
        bodyEl.innerHTML = '<tr><td colspan="6" class="loading-msg">No data rows</td></tr>';
        return;
    }

    bodyEl.innerHTML = previewRows.map(row => {
        const date = csvMapping.posted_at >= 0 ? parseDateStr(row[csvMapping.posted_at]) || row[csvMapping.posted_at] || "" : "";
        const desc = csvMapping.description >= 0 ? escapeHtml(row[csvMapping.description] || "") : "";
        const payee = csvMapping.payee >= 0 ? escapeHtml(row[csvMapping.payee] || "") : "";
        const memo = csvMapping.memo >= 0 ? escapeHtml(row[csvMapping.memo] || "") : "";
        let amount = csvMapping.amount >= 0 ? parseAmount(row[csvMapping.amount]) : 0;
        if (negate) amount = -amount;
        const amtClass = amount < 0 ? "negative" : "positive";
        return `<tr>
            <td class="txn-date">${escapeHtml(date)}</td>
            <td>${desc}</td>
            <td>${payee}</td>
            <td>${memo}</td>
            <td class="amount-col ${amtClass}">${formatCurrency(amount)}</td>
        </tr>`;
    }).join("");

    const total = dataRows.length;
    document.getElementById("do-import-btn").textContent = `Import ${total} transaction${total !== 1 ? "s" : ""}`;
}

function showImportSection() {
    document.getElementById("import-section").style.display = "";
    document.getElementById("transaction-container").style.display = "none";
}

function hideImportSection() {
    document.getElementById("import-section").style.display = "none";
    document.getElementById("transaction-container").style.display = "";
    document.getElementById("csv-file-input").value = "";
    csvRows = [];
}

document.getElementById("import-csv-btn").addEventListener("click", () => {
    document.getElementById("csv-file-input").click();
});

document.getElementById("csv-file-input").addEventListener("change", (e) => {
    const file = e.target.files[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = (ev) => {
        csvRows = parseCSV(ev.target.result);
        if (csvRows.length < 2) {
            showImportSection();
            showMessage("import-msg", "CSV file is empty or has too few rows", "error");
            return;
        }

        const isHeader = detectHeader(csvRows[0]);
        document.getElementById("has-header").checked = isHeader;

        if (isHeader) {
            csvMapping = autoMapByHeaders(csvRows[0]);
        } else {
            csvMapping = autoMapByContent(csvRows);
        }

        hideMessage("import-msg");
        showImportSection();
        buildMappingUI();
        renderPreview();
    };
    reader.readAsText(file);
});

document.getElementById("has-header").addEventListener("change", () => {
    if (document.getElementById("has-header").checked && csvRows.length > 0) {
        csvMapping = autoMapByHeaders(csvRows[0]);
    } else {
        csvMapping = autoMapByContent(csvRows);
    }
    buildMappingUI();
    renderPreview();
});

document.getElementById("negate-amounts").addEventListener("change", renderPreview);

document.getElementById("cancel-import-btn").addEventListener("click", hideImportSection);

document.getElementById("do-import-btn").addEventListener("click", async () => {
    hideMessage("import-msg");

    if (csvMapping.posted_at === -1 || csvMapping.description === -1 || csvMapping.amount === -1) {
        showMessage("import-msg", "Date, Description, and Amount columns are required", "error");
        return;
    }

    const dataRows = getDataRows();
    const negate = document.getElementById("negate-amounts").checked;
    const transactions = [];

    for (const row of dataRows) {
        const date = parseDateStr(row[csvMapping.posted_at]);
        if (!date) continue;

        let amount = parseAmount(row[csvMapping.amount]);
        if (negate) amount = -amount;

        const txn = {
            posted_at: date,
            description: (row[csvMapping.description] || "").trim(),
            amount: amount.toFixed(2),
        };
        if (csvMapping.payee >= 0 && row[csvMapping.payee]) txn.payee = row[csvMapping.payee].trim();
        if (csvMapping.memo >= 0 && row[csvMapping.memo]) txn.memo = row[csvMapping.memo].trim();
        if (txn.description) transactions.push(txn);
    }

    if (transactions.length === 0) {
        showMessage("import-msg", "No valid transactions found", "error");
        return;
    }

    const btn = document.getElementById("do-import-btn");
    btn.disabled = true;
    btn.textContent = "Importing...";

    try {
        const data = await apiPostAuth(`/banking/accounts/${accountId}/import`, { transactions });
        hideImportSection();
        currentOffset = 0;
        loadTransactions();
        const msg = `Imported ${data.imported} transaction${data.imported !== 1 ? "s" : ""}` +
            (data.skipped > 0 ? `, ${data.skipped} duplicate${data.skipped !== 1 ? "s" : ""} skipped` : "");
        alert(msg);
    } catch (err) {
        showMessage("import-msg", err.message || "Import failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Import";
    }
});
