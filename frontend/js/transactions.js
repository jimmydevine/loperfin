requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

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
        let url = `/banking/transactions?limit=${pageSize}&offset=${currentOffset}&sort=${sortCol}&order=${sortOrder}`;
        if (filterCategory) url += `&category=${encodeURIComponent(filterCategory)}`;
        if (filterDateFrom) url += `&date_from=${filterDateFrom}`;
        if (filterDateTo) url += `&date_to=${filterDateTo}`;
        if (filterSearch) url += `&search=${encodeURIComponent(filterSearch)}`;
        const data = await apiGetAuth(url);

        if (!data.transactions || data.transactions.length === 0) {
            tbody.innerHTML = '<tr><td colspan="7" class="loading-msg">No transactions</td></tr>';
            document.getElementById("pagination").innerHTML = "";
            return;
        }

        tbody.innerHTML = data.transactions.map(txn => {
            const num = parseFloat(txn.amount);
            const amountClass = num < 0 ? "negative" : "positive";
            return `<tr>
                <td class="txn-date">${txn.posted_at || ""}</td>
                <td><a href="/accounts/${txn.account_id}">${escapeHtml(txn.account_name)}</a></td>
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
        tbody.innerHTML = '<tr><td colspan="7" class="loading-msg">Failed to load transactions</td></tr>';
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
