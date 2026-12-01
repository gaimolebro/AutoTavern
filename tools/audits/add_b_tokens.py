import json, io
B = [f'P372_M{i:02d}' for i in [2,5,7,11,12,13,14,15,21,22,23,24,28,30,32,35,36,39,47,53,54,55,61,62,64,65]]

def load(p): return json.load(io.open(p, encoding='utf-8'))
def save(p, d): io.open(p, 'w', encoding='utf-8').write(json.dumps(d, ensure_ascii=False, indent=1))

cards = load('crates/taverngym/data/cards.json')
by = {c['id']: c for c in cards['cards']}
for i in B:
    for cid in (i, i + '_G'):
        if cid in by: by[cid]['unimplemented'] = False
for cid in ('P372_M12', 'P372_M12_G'):
    if cid in by: by[cid]['keywords'] = [k for k in by[cid]['keywords'] if k != 'DIVINE_SHIELD']

base = dict(by['P372_M38t'])
def tok(id, name, zh, tier, atk, hp, races):
    c = dict(base)
    c.update(id=id, name=name, name_zh=zh, tier=tier, atk=atk, hp=hp, races=races,
             text='', text_zh='', keywords=[], golden='', normal='', pools=[], reachable=False,
             unimplemented=False, cost=0)
    return c

tokens = [tok('P372_M61t', 'Yur’Cha Ape', '猿猴', 1, 2, 2, ['BEAST']),
          tok('P372_M62t', 'Tentacle', '触手', 1, 1, 1, ['ABERRATION'])]
for c in tokens:
    if c['id'] not in by:
        cards['cards'].append(c); by[c['id']] = c
cards['meta']['count'] = len(cards['cards'])
save('crates/taverngym/data/cards.json', cards)

p = load('data/patches/37.2-cards.json')
pb = {c['id']: c for c in p['add_cards']}
for i in B:
    for cid in (i, i + '_G'):
        if cid in pb: pb[cid]['unimplemented'] = False
for cid in ('P372_M12', 'P372_M12_G'):
    if cid in pb: pb[cid]['keywords'] = [k for k in pb[cid]['keywords'] if k != 'DIVINE_SHIELD']
for c in tokens:
    if c['id'] not in pb:
        p['add_cards'].append(c); pb[c['id']] = c
p['meta']['counts']['tokens'] = 3
save('data/patches/37.2-cards.json', p)

print('cards', len(cards['cards']), 'patch', len(p['add_cards']))
print('remaining unimplemented P372', sum(1 for c in cards['cards'] if c['id'].startswith('P372_') and c.get('unimplemented')))
