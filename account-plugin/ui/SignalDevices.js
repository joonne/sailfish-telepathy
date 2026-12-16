.pragma library

// The phone, the account's primary device, as telepathy-signal's Devices
// interface numbers it.
var Primary = 1

// The devices linked to the phone, oldest link first.
function linked(devices) {
    return devices.filter(function (d) { return d.id !== Primary })
                  .sort(function (a, b) { return a.created - b.created })
}

function displayName(device, fallback) {
    return device.name !== "" ? device.name : fallback
}

// The text of a device's QR code, "sgnl://linkdevice?uuid=…&pub_key=…";
// telepathy-signal checks it again before linking.
function isDeviceLink(text) {
    var match = /^sgnl:\/\/linkdevice\?(.*)$/.exec(text.trim())
    if (!match)
        return false
    var keys = match[1].split("&").filter(function (pair) {
        return /^[^=]+=.+$/.test(pair)
    }).map(function (pair) { return pair.split("=")[0] })
    return keys.indexOf("uuid") >= 0 && keys.indexOf("pub_key") >= 0
}
