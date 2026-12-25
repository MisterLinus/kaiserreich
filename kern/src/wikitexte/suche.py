#!/usr/bin/env python3
"""Findet in "Wiki-Texte" alle Stellen zu einem Auftrag. Aendert dort nichts; schreibt nur in den Ordner hinter --nach.

  python3 suche.py finde --kern "Burg Falkenau; Schwur am See" [--auftrag auftrag.txt] --nach ../fund
  python3 suche.py lies "Burg Falkenau" "Hafenbund"        ganze Artikel ohne Linkadressen
  python3 suche.py lies "Hafenbund" --teil "Schwur"        nur passende Abschnitte
  python3 suche.py wort "Ernte" "Zoll"                     freie Wortsuche, wenn der Name fehlt

Dieselben Regeln stehen in Kaiserreich hinter "Fuer KI zusammenstellen".
"""
import argparse, collections, json, math, os, re, sys

HIER = os.path.dirname(os.path.abspath(__file__))
TEIL_ZEICHEN = 60000    # Groesse einer Fundstellen-Datei
LANG = 25000            # ab hier zeigt "lies" zuerst das Inhaltsverzeichnis
LINK = re.compile(r'\[([^\]\n]*)\]\(artikel:([\w-]+)\)')
UEBERSCHRIFT = re.compile(r'^(?:\[GEHEIM\] )?(#|\*\*[^\n]{0,85}$)')


def glatt(t):
    return re.sub(r'\[([^\]\n]*)\]\([^)\n]*\)', r'\1', t)


def lade(ordner):
    A = {}
    for w, _, ds in os.walk(ordner):
        for d in ds:
            if not d.endswith('.md') or d == 'LIESMICH.md':
                continue
            t = open(os.path.join(w, d), encoding='utf-8').read()
            m = re.search(r'^kennung: "(.*?)"', t, re.M)
            if not m:
                continue
            titel = re.search(r'^titel: (".*")$', t, re.M)
            geheim = re.search(r'^geheim: (\w+)', t, re.M)
            t = re.sub(r'<!--.*?-->\n?', '', t)
            kopf, _, text = t.partition('\n## Text\n')
            A[m.group(1)] = dict(name=json.loads(titel.group(1)) if titel else d[:-3], art=os.path.basename(w),
                                 geheim=geheim.group(1) if geheim else 'nein', kopf=kopf.split('---', 2)[-1].strip(),
                                 text=text.strip() if text else '', ein=set(), aus=set())
    A = dict(sorted(A.items()))
    for k, a in A.items():
        a['aus'] = {l for _, l in LINK.findall(a['kopf'] + a['text']) if l in A and l != k}
        for l in a['aus']:
            A[l]['ein'].add(k)
    return A


def rufnamen(A):
    """Lernt aus den Linktexten, welcher Artikel mit welchem Wort gemeint ist."""
    z = collections.defaultdict(collections.Counter)
    for a in A.values():
        for t, l in LINK.findall(a['text']):
            t = t.strip(' *_')
            if l in A and 4 <= len(t) <= 60 and t[0].isupper():
                z[t][l] += 1
    namen = {a['name']: k for k, a in A.items() if len(a['name']) > 3}
    sicher = {k: {A[k]['name']} for k in A}
    for t, c in z.items():
        k, n = c.most_common(1)[0]
        anteil = n / sum(c.values())
        if t not in namen and n >= 3 and anteil >= .6:
            namen[t] = k
        if n >= 10 and anteil >= .95:
            sicher[k].add(t)
    return namen, sicher


def muster(t):
    # "Kaiser Marquise I" trifft auch "Kaiser Marquises I."
    w = [re.escape(x) + (r"(?:s|es|n|')?" if len(x) > 3 else '') for x in t.split()]
    return r'(?<![\wäöüß-])' + r'\s+'.join(w) + r'(?![\wäöüß-])'


def namen_im_text(text, namen):
    gef = collections.Counter()
    for t in sorted(namen, key=lambda t: (-len(t), t)):
        if t.split()[0][:4] in text:
            text, n = re.subn(muster(t), '§', text)
            if n:
                gef[namen[t]] += n
    return gef


def geheim_je_absatz(text):
    """Setzt vor jeden Absatz in einem Geheim-Block eine eigene Marke, damit sie beim Ausschneiden bleibt."""
    aus, geheim = [], False
    for p in re.split(r'\n\s*\n', text):
        zeilen = []
        for z in p.split('\n'):
            if '[GEHEIM: Anfang' in z:
                geheim = True
            elif '[GEHEIM: Ende' in z:
                geheim = False
            elif z.strip() and z.strip() != '---':
                zeilen.append(('[GEHEIM] ' if geheim else '') + z)
        if zeilen:
            aus.append('\n'.join(zeilen).strip())
    return aus


def absaetze(a):
    return geheim_je_absatz(a['text'])


def finde(A, sicher, kern, neben):
    kern = sorted(kern)
    gew = {k: 1 / math.log(4 + len(A[k]['ein'])) for k in kern}
    reg = {k: re.compile('|'.join(muster(t) for t in sorted(sicher[k], key=len, reverse=True) if len(t) > 4) or r'$^') for k in kern}

    def treffer(p):
        g = glatt(p)
        return {l for _, l in LINK.findall(p) if l in kern} | {k for k, r in reg.items() if r.search(g)}
    punkte, stellen = collections.Counter(), {}
    for k, a in A.items():
        if k in kern:
            continue
        P = absaetze(a)
        T = [(i, treffer(p)) for i, p in enumerate(P)]
        T = [(i, t) for i, t in T if t]
        if T:
            alle = set().union(*[t for _, t in T])
            punkte[k] = sum(gew[s] for s in sorted(alle)) + .5 * sum(gew[s] for _, t in T for s in sorted(t)) ** .5
            stellen[k] = [i for i, _ in T]
    for s in kern:
        for l in sorted(A[s]['aus']):
            if l not in kern:
                punkte[l] += .5 / math.log(4 + len(A[l]['ein']))
    for n in neben:
        punkte[n] += 5
    return sorted(punkte, key=lambda k: (-round(punkte[k], 6), A[k]['name'], k)), stellen, treffer


def auszug(a, idx, treffer):
    P, nimm = absaetze(a), {}
    for i in idx:
        if UEBERSCHRIFT.match(P[i]):
            nimm[i] = 'k'
            for j in (i + 1, i + 2):
                if j >= len(P) or P[j].replace('[GEHEIM] ', '').startswith('#'):
                    break
                nimm[j] = 'v'
        else:
            nimm.setdefault(i, 's')
    aus = []
    for i in sorted(nimm):
        g = glatt(P[i])
        if nimm[i] == 'k' or (nimm[i] == 'v' and len(g) <= 900):
            aus.append(g)
        else:
            s = [x for x in re.split(r'(?<=[.!?])\s+(?=[A-ZÄÖÜ„"*])|\n', P[i]) if x.strip()]
            h = [glatt(x).strip() for x in s if treffer(x)]
            t = ' … '.join(h) if h else g[:900] + ' […]'
            aus.append('[GEHEIM] ' + t if g.startswith('[GEHEIM]') and not t.startswith('[GEHEIM]') else t)
    return aus


def marke(a):
    return {'ja': ' (GEHEIM)', 'teilweise': ' (teils geheim)'}.get(a['geheim'], '')


def main():
    for strom in (sys.stdout, sys.stderr):
        strom.reconfigure(encoding='utf-8')
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('was', choices=['finde', 'lies', 'wort'])
    p.add_argument('titel', nargs='*')
    p.add_argument('--kern', default='')
    p.add_argument('--auftrag')
    p.add_argument('--nach')
    p.add_argument('--teil')
    p.add_argument('--ordner', default=HIER)
    x = p.parse_args()
    if x.was == 'finde':
        if not x.nach:
            sys.exit('Bitte mit --nach einen Ordner ausserhalb von Wiki-Texte nennen.')
        ziel, hier = (os.path.normcase(os.path.realpath(o)) for o in (x.nach, x.ordner))
        if ziel == hier or ziel.startswith(os.path.join(hier, '')):
            sys.exit('--nach darf nicht in Wiki-Texte liegen.')
    A = lade(x.ordner)
    if not A:
        sys.exit('Keine Artikel gefunden. --ordner angeben.')
    namen, sicher = rufnamen(A)

    def such(t):
        t = t.strip()
        if t in namen:
            return namen[t]
        g = namen_im_text(t, namen)
        if g:
            return g.most_common(1)[0][0]
        print('NICHT GEFUNDEN:', t, '| aehnlich:', [n for n in namen if t.lower()[:6] in n.lower()][:6])

    if x.was == 'lies':
        for t in x.titel:
            k = such(t)
            if not k:
                continue
            a = A[k]
            text = glatt('\n\n'.join(absaetze(a)))
            print(f"\n===== {a['name']}{marke(a)} ({len(text)} Zeichen)\n{glatt(a['kopf'])}\n")
            if x.teil:
                teile = re.split(r'\n(?=#{1,6} )', text)
                print('\n\n'.join(s for s in teile if re.search(x.teil, s, re.I)))
            elif len(text) > LANG:
                print('LANG. Abschnitte (mit --teil "Wort" gezielt lesen):')
                for s in re.split(r'\n(?=#{1,6} )', text):
                    print(' ', len(s), s.split('\n')[0][:90])
            else:
                print(text)
        return
    if x.was == 'wort':
        r = re.compile('|'.join(x.titel), re.I)
        n = 0
        for a in A.values():
            for s in re.split(r'(?<=[.!?])\s+|\n', glatt('\n'.join(absaetze(a)))):
                if r.search(s):
                    n += 1
                    if n <= 150:
                        print(f"{a['name']}{marke(a)}: {s.strip()[:300]}")
        print(n, 'Treffer', '(nur 150 gezeigt, Suche eingrenzen)' if n > 150 else '')
        return

    kern = {k for k in (such(t) for t in x.kern.split(';') if t.strip()) if k}
    auftrag = open(x.auftrag, encoding='utf-8').read() if x.auftrag else ''
    neben = set(namen_im_text(auftrag, namen)) - kern
    if not kern:
        kern, neben = neben, set()
    if not kern:
        sys.exit('Kein Kernartikel gefunden. Bitte mit --kern "Titel; Titel" nennen.')
    rang, stellen, treffer = finde(A, sicher, kern, neben)
    os.makedirs(x.nach, exist_ok=True)
    for d in os.listdir(x.nach):
        if re.fullmatch(r'fundstellen-\d+\.txt', d):
            os.remove(os.path.join(x.nach, d))
    dateien, puffer = [], ''
    for r, k in enumerate(rang, 1):
        if k in stellen:
            s = auszug(A[k], stellen[k], treffer)
            block = f"[{r}] {A[k]['name']} – {A[k]['art']}{marke(A[k])}\n" + '\n'.join(s) + '\n\n'
            if puffer and len(puffer) + len(block) > TEIL_ZEICHEN:
                dateien.append(puffer)
                puffer = ''
            puffer += block
    dateien.append(puffer)
    for i, d in enumerate(dateien, 1):
        open(os.path.join(x.nach, f'fundstellen-{i}.txt'), 'w', encoding='utf-8', newline='\n').write(d)
    print('KERN (ganz lesen):')
    for k in sorted(kern, key=lambda k: A[k]['name']):
        print(f"  {A[k]['name']}{marke(A[k])} | {len(glatt(A[k]['text']))} Zeichen")
    if neben:
        print('IM AUFTRAG GENANNT:', '; '.join(sorted(A[k]['name'] for k in neben)))
    print(f'FUNDSTELLEN: {len(stellen)} Artikel, {sum(map(len, dateien))} Zeichen in {len(dateien)} Dateien unter {x.nach}, Wichtigstes zuerst')
    print('RANGLISTE (Rang Name | Zeichen ganz | Fundstellen):')
    for r, k in enumerate(rang[:80], 1):
        print(f"  {r} {A[k]['name']}{marke(A[k])} | {len(glatt(A[k]['text']))} | {len(stellen.get(k, []))}")


if __name__ == '__main__':
    main()
