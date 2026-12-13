# Test plugins (test aids)

A test plugin is a small data plugin of our own, written by our own writer (`crates/fo4-testplugin`), that
places a test cell of known records so that a measuring session can read the running game in a clean case. It is
a test aid, never game data and never part of a play run.

## Method

- A **case file** (JSON, `fo4_testplugin::case::Case`) names every record by a role of ours (`ours:ROLE`) and a
  master record only by plugin and object id (`Master.esm:HEX`). Case files stay outside the repository, like
  situation files; tests use the synthetic case in `crates/fo4-testplugin/tests/synthetic.rs`.
- The plugin holds records of its own only: no override, nothing of the masters copied beyond FormID words that
  name master records, no game text, no asset path. Texts are written inline (the plugin is not localized).
- A record may carry a fixed `object_id`. A later version of a plugin gives its new records ids above the earlier
  version's, so every id a bench session already knows stays the same. A reference may be written initially
  disabled (`disabled`, record flag 0x800, carried by 1,111 interior references of the base master; a pending
  reading that the cell itself checks).
- `fo4-testplugin build CASE OUT_DIR` writes the plugin, `<plugin>.ids.json` (role, kind, object id, editor id),
  `<plugin>.scripts.json` (each script the plugin names: where it is attached, the fragment functions and the
  properties it must declare) and `<plugin>.sha256` (the plugin's and the case file's hashes). The same case gives
  the same bytes.
- Kinds and layouts follow the base game's masters as our readers count them: form version 131, header version
  0.95 (every add-on master of the base game stores 0.95 and depends on the base master as a test plugin does;
  the base master alone stores 1.0; our reader accepts both), object ids from 0x800 (the lowest an add-on master
  uses), the add-on masters' top group order, interior blocks and sub-blocks from the cell's id (1,224 of 1,224
  interior cells), the persistent flag 0x400 on every reference of a persistent children group and on none of a
  temporary one (30,403 and 534,009 references). Subrecord orders are the most frequent order of each kind
  (`crates/fo4-testplugin/src/views.rs` names each); a record outside it is refused by the view.

## Checks that need no game

`build` refuses to write a plugin that fails any of them; `check PLUGIN [MANIFEST]` runs them again.

- **Structure:** header flags, version and masters; every group and record inside its parent; the record count
  in `HEDR`; no empty group; top groups of kind 0 in order; interior block, sub-block and children groups; the
  persistent flag against the group kind; every FormID of the plugin's own index, in range and unique.
- **Read-back:** every record read by its view to the last subrecord, written again from the view and by the
  record writer byte for byte; every VMAD read and written again equal; every FormID word (condition
  parameters by function, global comparisons, run-on references, forced references, VMAD object properties,
  base objects, enable parents) resolves to a record of the kind its field names; alias properties name an alias
  of their quest; fragments name stages and log entries the quest holds; a cell's references read back as its
  children. With a manifest whose plugins are the plugin's masters, master words resolve against the masters.
- **The game's own records:** `rebuild MANIFEST [CAP]` reads every record of the base master of each kind a test
  plugin writes (GLOB, KYWD, ACTI, CELL, REFR, QUST) and writes again those inside the view from the view. On one
  installation of 1.10.163: 1,346 GLOB, 2,590 KYWD, 300 ACTI, 579 CELL, 676,845 REFR and 1,336 QUST came back byte
  for byte, with 2,414 VMAD subrecords, and none differed; the rest hold subrecords the views do not write and
  are counted by reason. The ignored tests in `crates/fo4-testplugin/tests/game_data.rs` run both checks on a
  user's own installation (`FO4_MANIFEST`, `FO4_TESTPLUGIN`).

## Collision under the player: check before the bench

A model's bounds do not show holes in its collision. Before a case goes to a bench, every point where the player
enters or stands is dropped on the cell's placed collision by our own walk model, with the plugin overlaid on the
masters: `fo4-unpack walk PROFILE CELL --drops POINTS --under-hypotheses --overlay-plugin PLUGIN` (and
`cell-collision` for each placed body). The first quest lab floor showed why: a floor piece whose bounds covered
the room had a hole of about 380 units in its collision, under the entry point; the walk model found no ground
there and the bench saw the player sink. The replacement floor is a grid of one tile whose collision our reader
gives as a closed box of 12 triangles, and every drop of a dense grid over it, seams included, rests on its top.
This prediction rests on pending collision rules; the bench's first reading in a cell is the player's height.

## What a test-cell result can and cannot establish

- Every result read with a test plugin loaded is labelled `profile: test` and names the plugin's sha256. It is
  at best `observed`: it shows what the game did with records we wrote, never that a rule holds for the game's
  own data. A rule moves to `supported` only through a run on the vanilla profile, or a confirmation run whose
  predictions are hashed beforehand and whose cases include the game's own records.
- A test cell can refute a rule outright: one clean counterexample is enough.
- It cannot speak for fields the plugin does not write (a view refuses them), for localized texts, for records
  that override a master, or for anything the writer's own choices could cause (a layout the game rebuilds on
  load, a missing model). Where the result could come from our writing rather than from the rule, the result
  says so and the rule stays pending.
- The checks above prove that our readers read back what our writer wrote and that the writer reproduces the
  game's own records within the views. They do not prove that the game accepts the plugin: the bench session's
  cell check (plugin index, every record found, every quest started where it should be) comes first, and a cell
  that fails it yields no result.
