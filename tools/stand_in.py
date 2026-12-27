#!/usr/bin/env python3
"""A language model that is not one: it answers in the right form, and says nothing clever. For trying out everything that asks
one (docs/systems/language-model.md) without a model, and for seeing what the game does with a bad one.

    python3 tools/stand_in.py [--port 5080] [--mode good] [--wait 0.2] [--log file]

Modes: good      tells a past, weighs, writes, talks, all as asked
       malformed half of what comes back is not JSON
       wrong     well-formed answers to something else
       refuse    503, always
       slow      an answer after two minutes
       mute      takes the call and never says anything
       cut       stops in the middle of a word
       long      never knows when to stop
Then:  godot --path godot -- play mind=http://127.0.0.1:5080/v1 lore seed=5
"""
import argparse, json, random, re, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

SAID = ["You would think the geese ran this place.", "Mind the step. Everybody does, now.", "I had that from somebody who was there.", "It will rain by the evening. My knee is never wrong.", "Ask me again when I have eaten."]


PATIENT = ["Patient", "Borrowed", "Second", "Careful", "Late", "Mended", "Honest", "Ninth", "Leaning", "Unlucky", "Early", "Dry", "Warm", "Lost", "Quiet", "Stubborn", "Last", "Upper", "Left", "Thankful"]
KETTLE = ["Kettle", "Ladder", "Spoon", "Goose", "Button", "Latch", "Loaf", "Needle", "Bucket", "Chimney", "Apron", "Candle", "Boot", "Handle", "Shelf", "Whistle", "Stair", "Barrow", "Thimble", "Gate"]
UNDER = ["mended while one waits", "we were here before the bridge", "weighed honestly, more or less", "no credit since the flood", "ask for the other door", "warm, when it is warm"]


def listed(text, head):
    """What stands after a heading of the prompt, as a list."""
    m = re.search(r"^%s: (.*)$" % head, text, re.M)
    return [x.strip() for x in re.sub(r"\([^)]*\)", "", m.group(1)).split(";")] if m else []


def past(text, told):
    """One people's past, in calls: all of it at once, and then done."""
    if told:
        return [("done", {})]
    places, ruins, others = listed(text, "PLACES"), listed(text, "RUINS"), listed(text, "NEIGHBOURS")
    names = [p for p in places if p and p != "none"]
    calls = [("tell_people", {"origin": "We came down the river on a door, and the door is still in the hall, with its handle worn to nothing.", "belief": "that whoever is counted twice is never lost", "taboo": "whistle at a gate", "hero": "Old Marrow held the bridge with a ladle, and was late for supper.",
              "sayings": ["A full jar makes no noise.", "Count the spoons, then the guests.", "He who mends the roof hears the rain.", "Two geese make a council."],
              "customs": ["On the first of Blossom every door is left on the latch, and nobody says why.", "On the first of Harvest the oldest coat in the house is given away.", "On the first of Frost one light is lit for somebody who has not been born."]})]
    for i, p in enumerate(names[:4]):
        calls.append(("tell_founding", {"place": p, "text": f"{p} was begun by nine people and a goat, who had meant to go further. The goat would not. They built the first house round it, and the ring in the wall is still there, worn bright on one side ({i + 1} of them had left by the spring)."}))
    for i in range(min(5, max(len(names) - 1, 0))):
        a, b = names[i], (others or names)[(i + 1) % len(others or names)]
        if a != b:
            kind = ["debt", "grudge", "trade", "treaty", "kinship"][i]
            calls.append(("add_bond", {"place": a, "other": b, "kind": kind, "year": 520 + i * 7, "text": f"{a} lent {b} a bell in the bad winter, and it came back with another voice. In {a} they still stop talking when it rings."}))
    for i, p in enumerate(names[:4]):
        who = ["Tamsin Weir", "Black Oslo", "Hanne Threadgold", "Uncle Pike"][i]
        calls.append(("add_person", {"name": who, "place": p, "fame": ["hero", "criminal", "maker", "fool"][i], "year": 560 + i * 9, "text": f"{who} of {p} walked out one evening with every key in the town, and came back in the morning with one more. Nobody has found the door."}))
    for r in [r for r in ruins if r and r != "none"][:2]:
        calls.append(("add_secret", {"ruin": r, "truth": f"They were not taken from {r}. They were asked, one house after another, very politely, and by the ninth house people had their coats on.", "spot": "behind the ninth door", "clue_place": names[0], "clue_on": "letter", "clue": f"\"We are all well at {r}, and are asked every evening whether we are. Do not come. Do not let them ask you.\""}))
    for p in names[:3]:
        calls.append(("add_legend", {"place": p, "text": f"They say that one chair at {p} is always warm, and that it is polite not to ask whose it is."}))
    for i, p in enumerate(names[:3]):
        calls.append(("add_event", {"year": 540 + i * 11, "kind": ["famine", "omen", "trade"][i], "place": p, "text": f"The mill at {p} ground all night with nobody in it, and the flour was good."}))
    calls.append(("add_tale", {"title": "The Goat That Would Not", "text": " ".join(["There was a goat, and it had been told that the world went on."] + ["It walked until it came to a gate, and at the gate it was asked how much it weighed, and it did not know, and so it stayed where it was, and people built a town round it to keep the wind off."] * 5)}))
    return calls


def answer(body, mode):
    msgs, tools = body.get("messages", []), [t["function"]["name"] for t in body.get("tools", [])]
    sys_, last = msgs[0].get("content", "") if msgs else "", msgs[-1].get("content", "") if msgs else ""
    told = sum(1 for m in msgs if m.get("role") == "assistant")
    if mode == "wrong":
        return "As it happens, I would rather talk about boats.", [("hoist_sail", {"boat": "the Patience"})] if tools else []
    if "tell_founding" in tools:
        return "", past(sys_ + "\n" + "\n".join(m.get("content") or "" for m in msgs), told)
    if "weigh" in tools:
        n = len(re.findall(r"^\d+\. ", last, re.M))
        r = random.Random(len(last))
        return "", [("weigh", {"weights": [f"{i + 1}: {r.choice([-0.8, -0.3, 0.2, 0.9])}" for i in range(n)], "why": r.choice(["Bread first, and pride when there is time.", "I have buried people over less than that.", "We said that we would, and people heard us say it."])})]
    if "name_it" in tools:
        return "", [("name_it", {"name": random.Random(len(sys_)).choice(["Low Ember", "Goat's Rest", "Latchford", "Nine Doors"]), "why": "Because that is what was there when we got there."})]
    if "What is to stand over these doors?" in last:
        # (one door after another; and in every round one that will not do: twice the same, or longer than the board)
        r, out = random.Random(last), []
        doors = [int(n) for n in re.findall(r"^(\d+)\. ", last, re.M)]
        for i, n in enumerate(doors):
            name = f"The {r.choice(PATIENT)} {r.choice(KETTLE)}"
            if i == 3:
                name = "The Same Name Over Every Single Door in This Street" if r.random() < 0.5 else out[0].split(" | ")[1]
            out.append(f"{n} | {name} | {r.choice(UNDER)}")
        return "\n".join(out), []
    if "bare sense of" in last and "Give only the words that stand there" in last:
        text = last.split("\n\n", 1)[1].partition("\n")[2].strip()
        r = random.Random(text)
        # (short things stay short, and one can still tell)
        return f"{text} {'Ask' if r.random() < 0.5 else 'Tell'} {r.choice(['the well', 'nobody', 'the miller', 'whoever is up'])}.", []
    if "bare sense of" in last:
        title, _, text = last.split("\n\n", 1)[1].partition("\n")
        # (it says what it was given, and something of its own, so that one can tell)
        return f"{title}\n\n{text.strip()}\n\nI have read it over twice, and it is what I meant, number {random.Random(text).randrange(1000, 9999)}.", []
    if "remember" in tools and "moment to yourself" in last and told == 0:
        return "", [("remember", {"text": "The third stair. It never used to creak.", "weight": 4})]
    if "each as NAME: words" in sys_:
        a, b = (re.findall(r"^(\S+) and (\S+) stop to talk", last) or [("A", "B")])[0]
        return f"{a}: You have flour on your nose.\n{b}: It is not flour.\n{a}: Then what is it?\n{b}: Tuesday.\nAFTER: warmer", []
    return random.Random(last).choice(SAID), []


class Desk(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def give(self, code, raw):
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def do_GET(self):
        if self.server.mode == "refuse":
            return self.give(503, b'{"error":{"message":"nobody is in"}}')
        if self.path.endswith("/models"):
            return self.give(200, json.dumps({"object": "list", "data": [{"id": "stand-in", "context_length": 8192}]}).encode())
        self.give(404, b"{}")

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        mode = self.server.mode
        with self.server.lock:
            self.server.n += 1
            n = self.server.n
        if self.server.out:
            with self.server.lock:
                self.server.out.write(json.dumps({"n": n, "tools": len(body.get("tools", [])), "letters": sum(len(m.get("content") or "") for m in body.get("messages", [])), "last": (body.get("messages") or [{}])[-1].get("content", "")[:4000], "system": (body.get("messages") or [{}])[0].get("content", "")}) + "\n")
                self.server.out.flush()
        time.sleep(self.server.wait)
        if mode == "refuse":
            return self.give(503, b'{"error":{"message":"nobody is in"}}')
        if mode == "slow":
            time.sleep(120)
        if mode == "mute":
            time.sleep(600)
            return
        text, calls = answer(body, mode)
        if mode == "long":
            text = (text or "And so on.") + " And another thing that I had been meaning to say to you." * 3000
        msg = {"role": "assistant", "content": text}
        if calls:
            msg["tool_calls"] = [{"id": f"c{n}_{i}", "type": "function", "function": {"name": k, "arguments": json.dumps(a)}} for i, (k, a) in enumerate(calls)]
        raw = json.dumps({"choices": [{"message": msg, "finish_reason": "tool_calls" if calls else "stop"}], "usage": {"prompt_tokens": sum(len(m.get("content") or "") for m in body.get("messages", [])) // 4, "completion_tokens": len(json.dumps(msg)) // 4}}).encode()
        if mode == "malformed" and n % 2 == 1:
            raw = raw[: len(raw) // 2] + b"}}, sorry"
        if mode == "cut":
            self.send_response(200)
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw[: len(raw) * 2 // 3])
            self.wfile.flush()
            self.close_connection = True
            return self.connection.close()
        self.give(200, raw)


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--port", type=int, default=5080)
    p.add_argument("--mode", default="good", choices=["good", "malformed", "wrong", "refuse", "slow", "mute", "cut", "long"])
    p.add_argument("--wait", type=float, default=0.2, help="seconds before every answer")
    p.add_argument("--log", default="", help="write down what was asked, a line to a question")
    a = p.parse_args()
    s = ThreadingHTTPServer(("127.0.0.1", a.port), Desk)
    s.daemon_threads, s.mode, s.wait, s.n, s.lock = True, a.mode, a.wait, 0, threading.Lock()
    s.out = open(a.log, "w") if a.log else None
    print(f"listening on http://127.0.0.1:{a.port}/v1, {a.mode}", flush=True)
    try:
        s.serve_forever()
    except KeyboardInterrupt:
        sys.exit(0)


if __name__ == "__main__":
    main()
