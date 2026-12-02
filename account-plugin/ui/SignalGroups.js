.pragma library

// Our membership in a group, as telepathy-signal's Groups interface gives it.
var Member = 0
var Invited = 1 // invited by our account
var InvitedByNumber = 2 // invited by our phone number; accepted as our account

// The Groups interface of the account with this E.164 number.
function path(number) {
    return "/io/github/sailfish_telepathy/Signal/" + number.replace("+", "")
}

// The localUid and remoteUid with which Messages opens the group's
// conversation: the account's Telepathy path and the group's id.
function conversation(accountId, group) {
    return ["/org/freedesktop/Telepathy/Account/signal/signal/signal_" + accountId, group.id]
}

function byTitle(a, b) {
    return a.title.toLowerCase().localeCompare(b.title.toLowerCase())
}

function isInvitation(group) {
    return group.membership === Invited || group.membership === InvitedByNumber
}

// The invitations and the groups we are in, each sorted by title.
function sections(groups) {
    return {
        "invitations": groups.filter(isInvitation).sort(byTitle),
        "groups": groups.filter(function (g) { return g.membership === Member }).sort(byTitle)
    }
}

// Every invitation can be accepted, whether sent to our account or number.
function canAccept(group) {
    return isInvitation(group)
}

function displayTitle(group, fallback) {
    return group.title !== "" ? group.title : fallback
}
