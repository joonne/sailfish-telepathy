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

// Whether a PIN keeps registration lock on, from what signal-register said
// when the page opened (hadPin) and what the page has done since (state).
// After a failed removal the lock may be off, but the PIN can be removed again.
function hasPin(hadPin, state) {
    if (state === "set")
        return true
    if (state === "removed")
        return false
    return hadPin
}

// Whether setting or removing a PIN is under way.
function busy(state) {
    return state === "setting" || state === "removing"
}

// Whether "Remove PIN" is offered.
function canRemove(hadPin, state) {
    return hasPin(hadPin, state) && !busy(state)
}
