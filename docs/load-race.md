# Load Race

ACE does not expose official `-car` / `-track` launch flags. This app writes a Race Weekend session handoff, then starts the game.

## Files written

Under `%USERPROFILE%\Saved Games\ACE\ACE Campaign\`:

| File | Purpose |
|---|---|
| `sessions/round_N.json` | Versioned campaign Race Weekend payload |
| `ace_launch_order.json` | Active handoff for the latest Load Race |
| `sessions/round_N_launcher_fragment.json` | Debug fragment shaped like Race Weekend JSON |

## Launch flow

1. Round must be unlocked
2. Write session files from campaign + round settings
3. Start ACE via `steam://rungameid/3058630`, or fall back to `AssettoCorsaEVO.exe`

## Notes

Session tokens may need tuning against your installed ACE build after game updates. Full in-cockpit auto-setup is unofficial and can break across patches.
