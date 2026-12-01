.pragma library

// The services the page shares to, by their share method.
var Methods = { "SignalShare": "signal", "TelegramShare": "telegram" }

// Where Mission Control keeps each service's accounts; an account is named
// after its id in Settings' accounts.
var AccountPaths = {
    "signal": "/org/freedesktop/Telepathy/Account/signal/signal/signal_",
    "telegram": "/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/telegram_"
}

function serviceOf(methodId) {
    return Methods[methodId]
}

function accountPath(service, accountId) {
    return AccountPaths[service] + accountId
}

// telepathy-signal's Share interface for the account with this E.164 number.
function sharePath(number) {
    return "/io/github/sailfish_telepathy/Signal/" + number.replace("+", "")
}

// Whether the page puts the message in the conversation history itself, as
// Messages does: Haze cannot, telepathy-signal does it on its own.
function writesHistory(service) {
    return service === "telegram"
}

// The D-Bus call that shares the files to the chat of the account with this
// number; eventId is the history event the page made, if any.
function shareCall(service, number, chat, configuration, caption, eventId) {
    if (service === "telegram") {
        return { "service": "io.github.sailfish_telepathy.Haze",
                 "path": "/io/github/sailfish_telepathy/Haze",
                 "iface": "io.github.sailfish_telepathy.Haze.Share",
                 "method": "ShareFiles",
                 "args": [number, chat, configuration, caption, eventId] }
    }
    return { "service": "org.freedesktop.Telepathy.ConnectionManager.signal",
             "path": sharePath(number),
             "iface": "io.github.sailfish_telepathy.Signal.Share",
             "method": "ShareFiles",
             "args": [chat, configuration, caption] }
}

function kindOf(type) {
    var kinds = ["image", "video", "audio"]
    var major = (type || "").split("/")[0]
    return kinds.indexOf(major) >= 0 ? major : "file"
}

// The text that tells of the share in the history: the caption, then a line
// for each file, such as "[image] view.jpg".
function sharedText(caption, configuration) {
    var lines = caption ? [caption] : []
    ;(configuration.resources || []).forEach(function (resource) {
        lines.push("[" + kindOf(resource.type) + "] " + resource.name)
    })
    return lines.join("\n")
}

// The account's conversations, newest first, as { chat, group, label }: chat
// is the peer's or the group's ID in the service, group the history's ID for
// the conversation.
function chats(contactGroups, account) {
    var found = []
    contactGroups.forEach(function (contactGroup) {
        var name = (contactGroup.displayNames || []).filter(function (n) { return n !== "" })[0]
        contactGroup.groups.forEach(function (group) {
            if (group.localUid !== account || group.remoteUids.length !== 1)
                return
            var chat = group.remoteUids[0]
            found.push({ "chat": chat, "group": group.id, "label": group.chatName || name || chat,
                         "endTime": group.endTime })
        })
    })
    return found.sort(function (a, b) { return b.endTime - a.endTime })
}
