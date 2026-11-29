.pragma library

// Our membership in a group, as telepathy-signal's Groups interface gives it.
var Member = 0
var Invited = 1 // invited by our account: can be accepted
var InvitedByNumber = 2 // invited by our phone number: can only be declined

// The Groups interface of the account with this E.164 number.
function path(number) {
    return "/io/github/sailfish_telepathy/Signal/" + number.replace("+", "")
}

function byTitle(a, b) {
    return a.title.toLowerCase().localeCompare(b.title.toLowerCase())
}

// The invitations and the groups we are in, each sorted by title.
function sections(groups) {
    var invited = function (g) { return g.membership === Invited || g.membership === InvitedByNumber }
    return {
        "invitations": groups.filter(invited).sort(byTitle),
        "groups": groups.filter(function (g) { return g.membership === Member }).sort(byTitle)
    }
}

function canAccept(group) {
    return group.membership === Invited
}

function displayTitle(group, fallback) {
    return group.title !== "" ? group.title : fallback
}
