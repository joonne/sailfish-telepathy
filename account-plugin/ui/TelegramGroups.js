.pragma library

// The localUid and remoteUid with which Messages opens a group's conversation:
// the account's Telepathy path and the group's room. Haze lists each group as
// [room, title].
function conversation(accountId, group) {
    return ["/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/telegram_" + accountId, group[0]]
}

function displayTitle(group, fallback) {
    return group[1] !== "" ? group[1] : fallback
}
