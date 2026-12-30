# Firm rule: which evidence may be offered for a requirement.
def eligible(req, ev):
    if ev["year"] < 2022:
        return False
    if "reference" in req["text"]:
        return ev["kind"] == "case-study"
    return True
