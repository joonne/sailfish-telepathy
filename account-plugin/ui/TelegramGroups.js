.pragma library
.import "TelegramAccount.js" as TelegramAccount

// The localUid and remoteUid with which Messages opens a group's conversation:
// the account's Telepathy path and the group's room. Haze lists each group as
// [room, title].
function conversation(accountId, group) {
    return [TelegramAccount.path(accountId), group[0]]
}

function displayTitle(group, fallback) {
    return group[1] !== "" ? group[1] : fallback
}
