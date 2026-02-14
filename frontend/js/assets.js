requireAuth();

document.getElementById("logout-link").addEventListener("click", (e) => {
    e.preventDefault();
    logout();
});

function formatCurrency(amount) {
    const num = parseFloat(amount);
    return num.toLocaleString("en-US", { style: "currency", currency: "USD" });
}

// ---- NHTSA vehicle data ----
const NHTSA_BASE = "https://vpic.nhtsa.dot.gov/api/vehicles";
let makesLoaded = false;

function populateYearDropdown() {
    const sel = document.getElementById("auto-year");
    const currentYear = new Date().getFullYear();
    for (let y = currentYear + 1; y >= 1980; y--) {
        const opt = document.createElement("option");
        opt.value = y;
        opt.textContent = y;
        sel.appendChild(opt);
    }
}

async function loadMakes() {
    if (makesLoaded) return;
    makesLoaded = true;
    try {
        const resp = await fetch(`${NHTSA_BASE}/GetMakesForVehicleType/car?format=json`);
        const data = await resp.json();
        const makes = (data.Results || [])
            .map(r => r.MakeName)
            .filter(Boolean)
            .sort((a, b) => a.localeCompare(b));
        const list = document.getElementById("make-list");
        list.innerHTML = makes.map(m => `<option value="${m}">`).join("");
    } catch (err) {
        // Silently fail — user can still type freely
    }
}

async function loadModels() {
    const make = document.getElementById("auto-make").value.trim();
    const year = document.getElementById("auto-year").value;
    const list = document.getElementById("model-list");
    list.innerHTML = "";
    if (!make || !year) return;

    try {
        const resp = await fetch(
            `${NHTSA_BASE}/GetModelsForMakeYear/make/${encodeURIComponent(make)}/modelyear/${year}?format=json`
        );
        const data = await resp.json();
        const models = (data.Results || [])
            .map(r => r.Model_Name)
            .filter(Boolean)
            .sort((a, b) => a.localeCompare(b));
        list.innerHTML = models.map(m => `<option value="${m}">`).join("");
        if (models.length > 0) {
            document.getElementById("auto-model").placeholder = "Start typing...";
        }
    } catch (err) {
        // Silently fail
    }
}

populateYearDropdown();

document.getElementById("auto-year").addEventListener("change", loadModels);
document.getElementById("auto-make").addEventListener("change", loadModels);

// ---- Asset type toggle ----
document.getElementById("asset-type").addEventListener("change", (e) => {
    document.getElementById("property-fields").style.display =
        e.target.value === "property" ? "" : "none";
    document.getElementById("auto-fields").style.display =
        e.target.value === "automobile" ? "" : "none";
    if (e.target.value === "automobile") loadMakes();
});

// ---- Show/hide form ----
document.getElementById("add-asset-btn").addEventListener("click", () => {
    document.getElementById("asset-form-card").style.display = "";
    document.getElementById("add-asset-btn").style.display = "none";
    if (document.getElementById("asset-type").value === "automobile") loadMakes();
});

document.getElementById("cancel-asset-btn").addEventListener("click", () => {
    document.getElementById("asset-form-card").style.display = "none";
    document.getElementById("add-asset-btn").style.display = "";
    document.getElementById("asset-form").reset();
    document.getElementById("property-fields").style.display = "";
    document.getElementById("auto-fields").style.display = "none";
    document.getElementById("model-list").innerHTML = "";
    document.getElementById("auto-model").placeholder = "Select make and year first";
});

// ---- VIN Decode ----
document.getElementById("decode-vin-btn").addEventListener("click", async () => {
    const vin = document.getElementById("auto-vin").value.trim();
    if (!vin) return;

    const btn = document.getElementById("decode-vin-btn");
    btn.disabled = true;
    btn.textContent = "Decoding...";

    try {
        const data = await apiPostAuth("/assets/vin-decode", { vin });
        if (data.year) document.getElementById("auto-year").value = data.year;
        if (data.make) document.getElementById("auto-make").value = data.make;
        if (data.year && data.make) await loadModels();
        if (data.model) document.getElementById("auto-model").value = data.model;
        if (data.trim) document.getElementById("auto-trim").value = data.trim;
        showMessage("asset-msg", "VIN decoded successfully", "success");
    } catch (err) {
        showMessage("asset-msg", err.message || "VIN decode failed", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Decode";
    }
});

// ---- Save Asset ----
document.getElementById("asset-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    hideMessage("asset-msg");

    const assetType = document.getElementById("asset-type").value;
    const body = {
        name: document.getElementById("asset-name").value,
        asset_type: assetType,
    };

    if (assetType === "property") {
        body.address = document.getElementById("prop-address").value || null;
        body.city = document.getElementById("prop-city").value || null;
        body.state = document.getElementById("prop-state").value || null;
        body.zip = document.getElementById("prop-zip").value || null;
    } else {
        body.vin = document.getElementById("auto-vin").value || null;
        body.year = parseInt(document.getElementById("auto-year").value) || null;
        body.make = document.getElementById("auto-make").value || null;
        body.model = document.getElementById("auto-model").value || null;
        body.trim_level = document.getElementById("auto-trim").value || null;
        body.mileage = parseInt(document.getElementById("auto-mileage").value) || null;
    }

    const btn = document.getElementById("save-asset-btn");
    btn.disabled = true;
    btn.textContent = "Saving...";

    try {
        const data = await apiPostAuth("/assets", body);
        document.getElementById("asset-form-card").style.display = "none";
        document.getElementById("add-asset-btn").style.display = "";
        document.getElementById("asset-form").reset();
        document.getElementById("property-fields").style.display = "";
        document.getElementById("auto-fields").style.display = "none";
        document.getElementById("model-list").innerHTML = "";
        document.getElementById("auto-model").placeholder = "Select make and year first";
        await loadAssets();
        if (data.valuation_warning) {
            showMessage("asset-msg", "Asset saved. " + data.valuation_warning, "success");
        } else {
            showMessage("asset-msg", "Asset added", "success");
        }
    } catch (err) {
        showMessage("asset-msg", err.message || "Failed to add asset", "error");
    } finally {
        btn.disabled = false;
        btn.textContent = "Save Asset";
    }
});

// ---- Render assets table ----
function renderAssets(assets) {
    const table = document.getElementById("assets-table");
    const noMsg = document.getElementById("no-assets");
    const tbody = document.getElementById("assets-body");

    if (!assets || assets.length === 0) {
        table.style.display = "none";
        noMsg.style.display = "";
        return;
    }

    noMsg.style.display = "none";
    table.style.display = "";

    tbody.innerHTML = assets.map(a => {
        const value = a.current_value ? formatCurrency(a.current_value) : "N/A";
        const range = (a.value_low && a.value_high)
            ? `${formatCurrency(a.value_low)} - ${formatCurrency(a.value_high)}`
            : "";
        const lastValued = a.last_valued_at
            ? new Date(a.last_valued_at).toLocaleDateString()
            : "Never";
        const typeLabel = a.asset_type === "property" ? "Property" : "Automobile";

        return `<tr>
            <td>${escapeHtml(a.name)}</td>
            <td>${typeLabel}</td>
            <td class="amount-col positive">${value}</td>
            <td class="amount-col">${range}</td>
            <td class="txn-date">${lastValued}</td>
            <td class="action-col">
                <button class="btn-refresh" data-id="${a.id}" title="Refresh Value">&#x21bb;</button>
                <button class="btn-remove btn-delete-asset" data-id="${a.id}">Delete</button>
            </td>
        </tr>`;
    }).join("");

    // Refresh value listeners
    tbody.querySelectorAll(".btn-refresh").forEach(btn => {
        btn.addEventListener("click", async () => {
            btn.disabled = true;
            hideMessage("asset-msg");
            try {
                await apiPostAuth(`/assets/${btn.dataset.id}/refresh`, {});
                await loadAssets();
                showMessage("asset-msg", "Value refreshed", "success");
            } catch (err) {
                showMessage("asset-msg", err.message || "Refresh failed", "error");
            } finally {
                btn.disabled = false;
            }
        });
    });

    // Delete listeners
    tbody.querySelectorAll(".btn-delete-asset").forEach(btn => {
        btn.addEventListener("click", async () => {
            if (!confirm("Delete this asset?")) return;
            btn.disabled = true;
            btn.textContent = "...";
            try {
                await apiDeleteAuth(`/assets/${btn.dataset.id}`);
                await loadAssets();
            } catch (err) {
                showMessage("asset-msg", err.message || "Delete failed", "error");
                btn.disabled = false;
                btn.textContent = "Delete";
            }
        });
    });
}

async function loadAssets() {
    try {
        const data = await apiGetAuth("/assets");
        renderAssets(data.assets || []);
    } catch (err) {
        showMessage("asset-msg", err.message || "Failed to load assets", "error");
    }
}

loadAssets();

// Load user profile for sidebar
(async () => {
    try {
        const data = await apiGetAuth("/user/profile");
        document.getElementById("user-name").textContent = data.user.name;
    } catch (err) {}
})();
