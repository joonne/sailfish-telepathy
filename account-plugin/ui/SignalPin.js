.pragma library

// Whether the text is a Signal PIN: at least four digits. Spaces around it
// are dropped, as signal-register drops them.
function isPin(text) {
    return /^[0-9]{4,}$/.test(text.trim())
}

// What keeps the two PIN entries from setting a PIN: "notPin" unless the first
// is a PIN, "different" unless the second matches it, else "".
function problem(pin, again) {
    if (!isPin(pin))
        return "notPin"
    return again.trim() === pin.trim() ? "" : "different"
}
