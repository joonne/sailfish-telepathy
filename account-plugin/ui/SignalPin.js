.pragma library

// What keeps the two PIN entries from setting a PIN: "notPin" unless the first
// is at least four digits, "different" unless the second matches it, else "".
// Spaces around either are dropped, as signal-register drops them.
function problem(pin, again) {
    var first = pin.trim()
    if (!/^[0-9]{4,}$/.test(first))
        return "notPin"
    return again.trim() === first ? "" : "different"
}
