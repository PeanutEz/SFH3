"""Read the declarative Stats_Missions.Init records; never run ActionScript.

Defaults mirror Stats_Missions.addItem and Stats_Misc.getGameMode. Scripted
traits, tutorial flags, special rules and enemy presets are recorded verbatim
and explicitly tagged; this file does not assert those runtime rules exist.
"""
from __future__ import annotations
from asset_layout import asset_path

import copy
import hashlib
import json
import re

from prepare_assets import SOURCE, OUT, dump


TOKEN = re.compile(r'\s*("(?:\\.|[^"\\])*"|-?\d+(?:\.\d+)?|[A-Za-z_$][\w$]*|[\[\]{}(),:])')


class LiteralReader:
    def __init__(self, source, environment=None):
        self.source = source
        self.offset = 0
        self.environment = environment or {}

    def token(self):
        match = TOKEN.match(self.source, self.offset)
        if not match:
            raise ValueError(f"Unsupported source expression at {self.source[self.offset:self.offset+60]!r}")
        self.offset = match.end()
        return match[1]

    def peek(self):
        match = TOKEN.match(self.source, self.offset)
        return match[1] if match else None

    def expect(self, expected):
        token = self.token()
        assert token == expected, (token, expected)

    def sequence(self, ending):
        values = []
        if self.peek() != ending:
            while True:
                values.append(self.value())
                if self.peek() != ",":
                    break
                self.token()
        self.expect(ending)
        return values

    def value(self):
        token = self.token()
        if token.startswith('"'):
            return json.loads(token.replace("\\'", "'"))
        if re.fullmatch(r"-?\d+(?:\.\d+)?", token):
            return float(token) if "." in token else int(token)
        if token == "null":
            return None
        if token in ("true", "false"):
            return token == "true"
        if token == "[":
            return self.sequence("]")
        if token == "{":
            obj = {}
            if self.peek() != "}":
                while True:
                    key = self.token()
                    key = json.loads(key) if key.startswith('"') else key
                    self.expect(":")
                    obj[key] = self.value()
                    if self.peek() != ",":
                        break
                    self.token()
            self.expect("}")
            return obj
        if token == "u":
            self.expect("(")
            args = self.sequence(")")
            defaults = ["", "", "", None]
            defaults[:len(args)] = args
            return dict(zip(("class", "specific", "name", "extra"), defaults))
        return copy.deepcopy(self.environment.get(token, {"source_identifier": token}))


def mode_settings():
    text = (SOURCE / "scripts/Stats_Misc.as").read_text(encoding="utf8")
    text = text.split("function getGameMode(", 1)[1].split("function getGunGameWeapon(", 1)[0]
    result = {}
    for match in re.finditer(r'case "([^"]+)":(.*?)(?:break;|\n\s*})', text, re.S):
        result[match[1]] = {
            "name": re.search(r'ob.name = "([^"]+)"', match[2])[1],
            "startscore": int(re.search(r'ob.startscore = (\d+)', match[2])[1]),
            "teams": re.search(r'ob.teams = (\w+)', match[2])[1] == "true",
        }
    return result


def extract_missions():
    path = SOURCE / "scripts/Stats_Missions.as"
    text = path.read_text(encoding="utf8")
    init = text.split("public static function Init()", 1)[1].split("setDefaultRewards();", 1)[0]
    maps = [json.loads(match[1]) for match in re.finditer(r'maps.push\((\{.*?\})\);', init, re.S)]
    modes = mode_settings()
    environment = {}
    records = []
    map_index = 0
    regular = 0
    challenges = 0
    event = re.compile(r'\b(enemies\s*=|traitOb\s*=|enemies\.push\(|addItem\()')
    for match in event.finditer(init):
        kind = match[1]
        reader = LiteralReader(init[match.end():], environment)
        if kind.startswith("enemies") and "=" in kind:
            environment["enemies"] = reader.value()
        elif kind.startswith("traitOb"):
            environment["traitOb"] = reader.value()
        elif kind == "enemies.push(":
            environment["enemies"].append(reader.value())
            reader.expect(")")
        else:
            args = reader.sequence(")")
            defaults = ["", "", 0, "", 0, 0, [], None, "", None, None]
            defaults[:len(args)] = args
            challenge, mode, score, map_id, team1, team2, rewards, units, desc, squad_extra, extra = defaults
            source_args = copy.deepcopy(defaults)
            if not mode:
                mode, map_id = maps[map_index]["mode"], maps[map_index]["map"]
                map_index += 1
                if not modes[mode]["teams"]:
                    team1, team2 = 1, 7
            if not score:
                score = modes[mode]["startscore"]
            if units is not None:
                team2 = len(units)
            extra = copy.deepcopy(extra or {})
            if challenge and not extra.get("raiseLvl"):
                extra["raiseLvl"] = 2
            index = len(records)
            # Source ordinary missions are unnamed. Preserve that fact and use
            # the same ordinal presentation the source menu constructs.
            source_num = challenges if challenge else regular
            name = challenge or f"Mission {source_num + 1}"
            tags = []
            if units:
                tags.append("enemy_presets_and_traits")
            if squad_extra:
                tags.append("squad_traits")
            tags.extend(f"extra:{key}" for key in extra)
            records.append({"id": f"mission_{index + 1:02}", "index": index, "number": index + 1, "source_num": source_num, "name": name, "challenge": challenge, "kind": "challenge" if challenge else "mission", "map": map_id, "mode": mode, "mode_name": modes[mode]["name"], "score": score, "team1": team1, "team2": team2, "rewards_source": rewards, "units": units, "description": desc, "extra": extra, "squad_extra": squad_extra or {}, "source_arguments": source_args, "unsupported_scripted_features": tags, "source": {"file": "scripts/Stats_Missions.as", "add_item_index": index}})
            challenges += bool(challenge)
            regular += not bool(challenge)
    assert map_index <= len(maps), (map_index, len(maps))
    return {"schema_version": 1, "source_sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "source": "Stats_Missions.Init + addItem; defaults from Stats_Misc.getGameMode", "missions": records, "mission_count": regular, "challenge_count": challenges, "unused_source_map_presets": maps[map_index:], "limitations": ["Challenge names, map, mode, score, team sizes, descriptions and declarative enemy/trait records come from original source.", "Ordinary missions are unnamed in source; Mission N is their source ordinal presentation.", "Rewards retain source declarations; random rewards and level-dependent cash are not pre-rolled.", "Scripted tutorial flags, enemy presets, traits and special challenges require runtime support; unsupported_scripted_features enumerates each dependency.", "Date-dependent daily mission is not frozen into this catalog."]}


def main():
    result = extract_missions()
    OUT.mkdir(parents=True, exist_ok=True)
    dump(asset_path('missions.json'), result)
    print(f"Derived {len(result['missions'])} original records: {result['mission_count']} missions, {result['challenge_count']} challenges")


if __name__ == "__main__":
    main()
