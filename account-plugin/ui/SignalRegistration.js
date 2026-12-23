.pragma library

// Returns the E.164 form of a typed phone number, or null if it is not one.
function parsePhone(text) {
    var phone = text.replace(/[ ()-]/g, "")
    return /^\+[0-9]{7,15}$/.test(phone) ? phone : null
}

// Returns the token from the captcha page's signalcaptcha:// redirect, or null
// for any other URL the captcha WebView visits.
function captchaToken(url) {
    var match = /^signalcaptcha:\/\/(.+)$/.exec(url)
    return match ? match[1] : null
}

// Returns the captcha token from the error page Gecko shows for the
// signalcaptcha:// redirect it cannot open, or null for any other page.
function captchaFromErrorPage(documentUri) {
    var match = /^about:neterror\?(?:.*&)?u=([^&]*)/.exec(documentUri)
    if (!match)
        return null
    try {
        return captchaToken(decodeURIComponent(match[1]))
    } catch (error) {
        return null
    }
}

// Reads signal-register's QR code: rows of 1 (dark) and 0 (light), one per
// line. Returns { size, dark: rows of booleans }, or null if it is not a
// square of them.
function qrModules(text) {
    var rows = text.split("\n")
    var size = rows.length
    if (text.length === 0 || !rows.every(function (row) { return /^[01]+$/.test(row) && row.length === size }))
        return null
    return {
        size: size,
        dark: rows.map(function (row) {
            return row.split("").map(function (module) { return module === "1" })
        })
    }
}

// Mission Control's object path for a Signal account, named after the
// Sailfish account id.
function accountPath(accountId) {
    return "/org/freedesktop/Telepathy/Account/signal/signal/signal_" + accountId
}
