/// All available categories in the system.
pub const ALL_CATEGORIES: &[&str] = &[
    "Expenses:Auto:Fees",
    "Expenses:Auto:Fuel",
    "Expenses:Auto:Parking",
    "Expenses:Auto:Repair/Maintenance",
    "Expenses:Bank Charge",
    "Expenses:Books",
    "Expenses:Cable/Internet",
    "Expenses:Credit Card Payment",
    "Expenses:Charity",
    "Expenses:Clothes",
    "Expenses:Computer",
    "Expenses:Education",
    "Expenses:Entertainment:Live Events",
    "Expenses:Entertainment:Music/Movies",
    "Expenses:Entertainment:Recreation",
    "Expenses:Entertainment:Travel",
    "Expenses:Food:Fast Food",
    "Expenses:Food:Groceries",
    "Expenses:Food:Restaurant",
    "Expenses:Gifts",
    "Expenses:Haircuts",
    "Expenses:Hobbies",
    "Expenses:Home:HOA Fees",
    "Expenses:Home:Repair",
    "Expenses:Insurance:Auto",
    "Expenses:Insurance:Health",
    "Expenses:Insurance:Life",
    "Expenses:Interest",
    "Expenses:Laundry/Dry Cleaning",
    "Expenses:Leisure",
    "Expenses:Loans:Mortgage",
    "Expenses:Loans:Other",
    "Expenses:Loans:Personal",
    "Expenses:Loans:Student",
    "Expenses:Merchandise",
    "Expenses:Medical Expenses",
    "Expenses:Other/Miscellaneous",
    "Expenses:Phone",
    "Expenses:Public Transportation",
    "Expenses:Services",
    "Expenses:Subscriptions",
    "Expenses:Supplies",
    "Expenses:Taxes",
    "Expenses:Utilities:Electric",
    "Expenses:Utilities:Garbage",
    "Expenses:Utilities:Gas",
    "Expenses:Utilities:Water",
    "Expenses:Withdrawal",
    "Income:Bonus",
    "Income:Credit Card Payment",
    "Income:Deposits",
    "Income:Gains",
    "Income:Gift",
    "Income:Interest",
    "Income:Other",
    "Income:Refunds",
    "Income:Salary",
    "Income:Tax Refund",
];

/// Categorize a transaction based on its description, payee, and amount.
/// Returns a colon-separated category path like "Expenses:Food:Groceries".
pub fn categorize_transaction(description: &str, payee: Option<&str>, amount: f64) -> String {
    let raw = format!(
        "{} {}",
        description.to_lowercase(),
        payee.unwrap_or("").to_lowercase()
    );
    let text: String = raw.split_whitespace().collect::<Vec<&str>>().join(" ");

    if amount > 0.0 {
        categorize_income(&text)
    } else {
        categorize_expense(&text)
    }
}

fn contains_any(text: &str, keywords: &[&str]) -> bool {
    keywords.iter().any(|kw| text.contains(kw))
}

fn categorize_income(text: &str) -> String {
    let cat = if contains_any(text, &["payroll", "direct dep", "salary", "wages", "paycheck"]) {
        "Salary"
    } else if contains_any(text, &["tax refund", "irs treas"]) {
        "Tax Refund"
    } else if contains_any(text, &["interest earned", "interest payment", "interest paid", "savings interest", "apy"]) {
        "Interest"
    } else if contains_any(text, &["bonus"]) {
        "Bonus"
    } else if contains_any(text, &[
        "payment thank you", "payment received", "online payment",
        "automatic payment", "autopay payment", "credit card payment",
        "card payment", "discover e-payment", "internet payment"
    ]) {
        "Credit Card Payment"
    } else if contains_any(text, &[
        "capital gain", "dividend", "realized gain", "unrealized gain",
        "investment income", "stock sale", "vanguard"
    ]) {
        "Gains"
    } else if contains_any(text, &[
        "refund", "return credit", "credit adjustment", "rebate", "reimbursement", "amazon mktplace pmts"
    ]) {
        "Refunds"
    } else if contains_any(text, &[
        "deposit", "transfer from", "xfer from", "ach deposit",
        "mobile deposit", "atm deposit",
    ]) {
        "Deposits"
    } else if contains_any(text, &["gift", "venmo", "zelle", "cashapp"]) {
        "Gift"
    } else {
        "Other"
    };
    format!("Income:{}", cat)
}

fn categorize_expense(text: &str) -> String {
    // Check more specific patterns first, then broader ones

    // Food: Fast Food (before Restaurant to avoid false matches)
    if contains_any(text, &[
        "mcdonald", "burger king", "wendy's", "wendys", "taco bell", "chick-fil-a",
        "chickfila", "subway", "chipotle", "starbucks", "dunkin", "popeyes",
        "sonic drive", "jack in the box", "five guys", "panda express",
        "domino", "pizza hut", "papa john", "little caesars", "kfc",
        "arby", "whataburger", "in-n-out", "wingstop", "jimmy john",
        "panera", "culver", "raising cane"
    ]) {
        return "Expenses:Food:Fast Food".to_string();
    }

    // Food: Groceries
    if contains_any(text, &[
        "kroger", "safeway", "publix", "whole foods", "trader joe", "aldi",
        "grocery", "walmart", "target", "costco", "sam's club", "sams club",
        "food lion", "piggly wiggly", "wegman", "h-e-b", "heb ",
        "sprouts", "harris teeter", "meijer", "winco", "market basket",
        "stop & shop", "stop and shop", "giant eagle", "shoprite",
        "winn-dixie", "winn dixie", "albertson", "vons",
    ]) {
        return "Expenses:Food:Groceries".to_string();
    }

    // Food: Restaurant
    if contains_any(text, &[
        "restaurant", "dining", "grubhub", "doordash", "uber eats", "ubereats",
        "postmates", "seamless", "opentable", "dine", "eatery", "bistro",
        "grill", "cafe ", "caffe", "tavern", "steakhouse", "sushi", "grape creek",
        "chuy's", "thundercloud", "texas roadhouse", "altdorf biergarten", "ka prow thai",
        "martinis seafood", "blue corn harvest", "jacks chophouse", "pizza", "market street",
        "salt grass", "saltgrass", "ka-prow", "garbos", "county line", "meanwhile brewing", "shadybrook",
        "rudy's country", "casa garci", "side eye pie", "rudys country", "side bar", "southside flying",
        "north italia", "fogonero", "pueblo viejo food", "safari winery", "stouts signature",
        "the kitchen", "asian fusion", "6th street happy c", "guy fieri", "zaza isla mujeres",
        "el arroyo", "rombauer", "clos du val"
    ]) {
        return "Expenses:Food:Restaurant".to_string();
    }

    // Auto: Fuel
    if contains_any(text, &[
        "shell oil", "chevron", "exxon", "mobil", "bp ", "speedway",
        "gas station", "marathon petro", "circle k", "sunoco", "valero",
        "racetrac", "quiktrip", "qt ", "wawa", "sheetz", "pilot ",
        "loves travel", "murphy oil", "fuel", "gasoline", "citgo",
        "shell"
    ]) {
        return "Expenses:Auto:Fuel".to_string();
    }

    // Auto: Parking
    if contains_any(text, &["parking", "park meter", "parkwhiz", "spothero"]) {
        return "Expenses:Auto:Parking".to_string();
    }

    // Auto: Repair/Maintenance
    if contains_any(text, &[
        "auto repair", "jiffy lube", "oil change", "autozone", "o'reilly auto",
        "advance auto", "tire", "meineke", "pep boys", "valvoline",
        "car wash", "firestone", "goodyear", "brake",
    ]) {
        return "Expenses:Auto:Repair/Maintenance".to_string();
    }

    // Auto: Fees
    if contains_any(text, &["dmv", "toll", "vehicle reg", "e-zpass", "ezpass", "fastrak", "ez tag", "eztag", "txtag", "travis vehreg"]) {
        return "Expenses:Auto:Fees".to_string();
    }

    // Services
    if contains_any(text, &["cloudflare", "camp bow wow", "roots behavioral", "identogo"]) {
        return "Expenses:Services".to_string();
    }

    // Leisure
    if contains_any(text, &["viva day spa", "uthealthphysic"]) {
        return "Expenses:Leisure".to_string();
    }

    // Insurance (check specific before generic)
    if contains_any(text, &["auto insurance", "car insurance"]) {
        return "Expenses:Insurance:Auto".to_string();
    }
    if contains_any(text, &[
        "health insurance", "blue cross", "bcbs", "aetna", "cigna",
        "united health", "unitedhealthcare", "anthem", "humana", "kaiser",
    ]) {
        return "Expenses:Insurance:Health".to_string();
    }
    if contains_any(text, &["life insurance"]) {
        return "Expenses:Insurance:Life".to_string();
    }
    if contains_any(text, &[
        "geico", "progressive", "state farm", "allstate", "liberty mutual",
        "farmers insurance", "nationwide", "usaa",
    ]) {
        return "Expenses:Insurance:Auto".to_string();
    }

    // Loans
    if contains_any(text, &[
        "student loan", "navient", "sallie mae", "mohela", "nelnet",
        "great lakes", "fedloan", "aidvantage",
    ]) {
        return "Expenses:Loans:Student".to_string();
    }
    if contains_any(text, &["mortgage", "citizens mtg"]) {
        return "Expenses:Loans:Mortgage".to_string();
    }
    if contains_any(text, &["personal loan"]) {
        return "Expenses:Loans:Personal".to_string();
    }
    if contains_any(text, &["loan payment", "loan pmt", "lending", "ac credit"]) {
        return "Expenses:Loans:Other".to_string();
    }

    // Utilities
    if contains_any(text, &[
        "electric", "power company", "duke energy", "dominion energy",
        "southern company", "entergy", "ppl electric", "con edison",
        "pacific gas", "pg&e", "veteran energy",
    ]) {
        return "Expenses:Utilities:Electric".to_string();
    }
    if contains_any(text, &["water util", "water dept", "water bill", "water authority", "city of austin t payment"]) {
        return "Expenses:Utilities:Water".to_string();
    }
    if contains_any(text, &["natural gas", "piedmont natural", "atmos energy"]) {
        return "Expenses:Utilities:Gas".to_string();
    }
    if contains_any(text, &["waste management", "garbage", "trash", "republic services", "waste connect", "texas disposal systems"]) {
        return "Expenses:Utilities:Garbage".to_string();
    }

    // Subscriptions (check before Entertainment since Netflix/Spotify overlap)
    if contains_any(text, &[
        "netflix", "spotify", "hulu", "disney+", "disneyplus", "hbo max",
        "hbomax", "apple music", "youtube premium", "amazon prime",
        "patreon", "subscription", "membership", "audible",
        "paramount+", "peacock", "crunchyroll", "digitalocean", "subscr",
        "homeagain", "quicken", "meetup", "simplefin bridge"
    ]) {
        return "Expenses:Subscriptions".to_string();
    }

    // Medical
    if contains_any(text, &[
        "pharmacy", "cvs", "walgreens", "rite aid", "doctor", "hospital",
        "medical", "dental", "dentist", "optom", "vision", "urgent care",
        "labcorp", "quest diagnostics", "copay", "family dent", "animalhosp",
        "san gabriels", "crestview vet", "central texas vet"
    ]) {
        return "Expenses:Medical Expenses".to_string();
    }

    // Phone
    if contains_any(text, &[
        "verizon", "t-mobile", "tmobile", "at&t wireless", "att wireless",
        "mint mobile", "cricket", "metro pcs", "metropcs", "boost mobile",
        "visible wireless", "google fi", "phone bill",
    ]) {
        return "Expenses:Phone".to_string();
    }

    // Cable
    if contains_any(text, &[
        "comcast", "spectrum", "xfinity", "cable", "cox comm",
        "frontier comm", "centurylink", "internet bill", "att internet", "optimum", "starlink"
    ]) {
        return "Expenses:Cable/Internet".to_string();
    }

    // Entertainment: Live Events
    if contains_any(text, &[
        "ticketmaster", "stubhub", "livenation", "live nation", "eventbrite",
        "axs.com", "seatgeek", "concourse pro", "see tickets", "seeticket",
        "empire control room", "concert", "festival", "comedy show",
        "long center", "kingdom"
    ]) {
        return "Expenses:Entertainment:Live Events".to_string();
    }

    // Entertainment: Music/Movies
    if contains_any(text, &["movie", "cinema", "amc theater", "regal cinema", "fandango", "prime video"]) {
        return "Expenses:Entertainment:Music/Movies".to_string();
    }
    if contains_any(text, &[
        "gym", "fitness", "recreation", "ymca", "planet fitness",
        "equinox", "orangetheory", "anytime fitness", "crossfit",
        "spacecon",
    ]) {
        return "Expenses:Entertainment:Recreation".to_string();
    }
    if contains_any(text, &[
        "airline", "hotel", "airbnb", "booking.com", "expedia",
        "southwest air", "delta air", "united air", "american air",
        "jetblue", "spirit air", "frontier air",
        "marriott", "hilton", "hyatt", "best western", "holiday inn",
        "vrbo", "travelocity", "kayak", "priceline", "americanair", "dtraveller"
    ]) {
        return "Expenses:Entertainment:Travel".to_string();
    }

    // Public Transportation
    if contains_any(text, &["uber", "lyft", "transit", "metro ", "bus pass", "subway"]) {
        return "Expenses:Public Transportation".to_string();
    }

    // Credit Card Payment
    if contains_any(text, &[
        "credit card payment", "card payment", "autopay payment",
        "payment thank you", "payment received", "online payment",
        "automatic payment", "discover e-payment",
    ]) {
        return "Expenses:Credit Card Payment".to_string();
    }

    // Bank Charge
    if contains_any(text, &[
        "overdraft", "bank fee", "service charge", "atm fee",
        "monthly maintenance", "nsf fee", "wire transfer fee", "atm transacation fee",
        "international purchase transaction fee"
    ]) {
        return "Expenses:Bank Charge".to_string();
    }

    // Interest (expense)
    if contains_any(text, &["interest charge", "finance charge"]) {
        return "Expenses:Interest".to_string();
    }

    // Education
    if contains_any(text, &["tuition", "university", "college", "school"]) {
        return "Expenses:Education".to_string();
    }

    // Home: HOA Fees
    if contains_any(text, &["hoa", "homeowner", "home owner", "association fee", "association dues", "sarahs creek"]) {
        return "Expenses:Home:HOA Fees".to_string();
    }

    // Home: Repair
    if contains_any(text, &[
        "home depot", "lowe's", "lowes", "menards", "ace hardware",
        "plumber", "plumbing", "electrician", "hvac", "roofing",
        "home repair", "home improvement", "handyman", "contractor",
        "sherwin-williams", "sherwin williams","whittlesey"
    ]) {
        return "Expenses:Home:Repair".to_string();
    }

    // Charity
    if contains_any(text, &["donation", "charity", "united way", "red cross", "goodwill"]) {
        return "Expenses:Charity".to_string();
    }

    // Taxes
    if contains_any(text, &["tax payment", "property tax", "irs", "state tax", "taxact", "hrb online tax"]) {
        return "Expenses:Taxes".to_string();
    }

    // Haircuts
    if contains_any(text, &["haircut", "barber", "salon", "great clips", "supercuts", "sport clips"]) {
        return "Expenses:Haircuts".to_string();
    }

    // Laundry
    if contains_any(text, &["laundry", "dry clean"]) {
        return "Expenses:Laundry/Dry Cleaning".to_string();
    }

    // Clothes
    if contains_any(text, &[
        "old navy", "gap ", "nordstrom", "tj maxx", "marshalls",
        "ross dress", "burlington", "clothing", "apparel",
        "h&m", "zara", "forever 21", "nike", "adidas",
    ]) {
        return "Expenses:Clothes".to_string();
    }

    // Merchandise
    if contains_any(text, &[
        "amazon", "ebay", "etsy", "shopify", "wayfair", "overstock",
        "wish.com", "aliexpress", "mercari", "poshmark", "paypal purchase",
        "redbubble", "hardkernel", "shelly usa", "petsmart", "amzn mktp",
        "whistle.com", "chewy.com", "academy sports", "netgate", "nine stars",
        "help em up", "vitamin shoppe"
    ]) {
        return "Expenses:Merchandise".to_string();
    }

    // Supplies
    if contains_any(text, &[
        "office depot", "staples", "office supply",
    ]) {
        return "Expenses:Supplies".to_string();
    }

    // Gifts
    if contains_any(text, &["gift"]) {
        return "Expenses:Gifts".to_string();
    }

    // Computer/Electronics
    if contains_any(text, &["best buy", "newegg", "micro center", "apple store"]) {
        return "Expenses:Computer".to_string();
    }

    // Books
    if contains_any(text, &["kindle", "books-a-million", "barnes & noble", "barnes and noble", "bookstore"]) {
        return "Expenses:Books".to_string();
    }

    // Withdrawal
    if contains_any(text, &[
        "atm withdrawal", "cash withdrawal", "atm cash", "withdraw", "atm transaction fee"
    ]) {
        return "Expenses:Withdrawal".to_string();
    }

    "Expenses:Other/Miscellaneous".to_string()
}
