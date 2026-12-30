#pragma once
namespace plan {
enum class State { absent, owned, unknown, locked };
enum class Action { skip, stage, remove, pending, refuse };
// Always reconcile against the build's compiled allowlist, never journal paths.
constexpr Action reconcile(bool owner, bool removal, State current) {
    if (!owner || current==State::unknown) return Action::refuse;
    if (current==State::locked) return Action::pending;
    if (current==State::absent) return removal?Action::skip:Action::stage;
    return removal?Action::remove:Action::skip;
}
}
