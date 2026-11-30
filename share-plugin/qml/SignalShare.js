.pragma library

// Mission Control names a Signal account after its id in Settings' accounts.
function accountPath(accountId) {
    return "/org/freedesktop/Telepathy/Account/signal/signal/signal_" + accountId
}

// telepathy-signal's Share interface for the account with this E.164 number.
function sharePath(number) {
    return "/io/github/sailfish_telepathy/Signal/" + number.replace("+", "")
}

// The account's conversations, newest first, as { chat, label }: chat is the
// peer's ACI or the group's public identifier.
function chats(contactGroups, account) {
    var found = []
    contactGroups.forEach(function (contactGroup) {
        var name = (contactGroup.displayNames || []).filter(function (n) { return n !== "" })[0]
        contactGroup.groups.forEach(function (group) {
            if (group.localUid !== account || group.remoteUids.length !== 1)
                return
            var chat = group.remoteUids[0]
            found.push({ "chat": chat, "label": group.chatName || name || chat,
                         "endTime": group.endTime })
        })
    })
    return found.sort(function (a, b) { return b.endTime - a.endTime })
}
