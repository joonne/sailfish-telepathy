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
