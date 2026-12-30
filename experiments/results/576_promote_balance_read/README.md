# 576: how strong Promote should be

**Recommended:** strength 1% → **2%** of the gap; ceiling 100% → **125%**, demand's cap with it; cost 3 credits + 2 energy →
**2 credits + 1 energy**; Trade Promotion 1,500 → **500 science**.

Nothing here changed play: shipped values, `RULES_REVISION` 252 and the golden fingerprint stand. Nationalist only; Humanist and
Rationalist weren't read.

## What promoting is worth

Credits a timeline from always promoting, against never (48 fresh seeds, timelines 2 / 3; a never-promoter nets 1.03M / 1.06M
as medium, 1.15M / 1.35M as skilled):

| Player | Values | Net of all command costs | After its science | Fleet strength |
|---|---|---|---|---|
| Medium | today | -24k (9k) / -6k (13k) | -117k (10k)* / -96k (13k)* | -7.8 (1.7)* / -8.2 (1.6)* |
| Medium | **recommended** | **+128k (10k)* / +146k (12k)*** | **+108k (10k)* / +130k (12k)*** | +0.3 (1.9) / +2.2 (1.7) |
| Skilled | today | +59k (11k)* / +76k (13k)* | -37k (11k)* / -34k (13k) | -6.4 (1.6)* / -7.5 (1.4)* |
| Skilled | **recommended** | **+266k (12k)* / +311k (17k)*** | **+229k (12k)* / +267k (17k)*** | -1.5 (1.9) / +4.0 (1.9) |

"Always" buys Trade Promotion every run it can; "never" doesn't. Changes are paired by seed, the standard error in brackets, `*`
past 3 of them. "After its science" also takes off Trade Promotion's science at 15 credits each, Buy Science's price.

**The bar** (staging default): after its science, more than 3 SE above zero for both tiers in timelines 2 and 3, with no fleet
weaker by more than 3 SE. The recommended point clears it. Today's fails it for both tiers.

**What cuts against it**

- **Skilled's first Resonator win slips.** It comes in timeline 2 in 31 of 48 careers always promoting, 40 of 48 never promoting (34 at
  today's values); the rest win in timeline 3. Paired, 14 careers lose the timeline 2 win and 5 gain one, so it is a hint and not
  proof. Medium goes slightly the other way: won by timeline 3 in 32 of 48 against 28, and only 12 at today's values.
- **Earth Tech made falls by more than four fifths** in timelines 2 and 3 (about -15k of 18k for medium, -17k of 21k for skilled).
  Promoting at today's values already costs more than half of it. The science price isn't the cause: 500 science alone leaves the
  fall where it was.
- **Skilled's timeline 1 only breaks even:** -3k (6k) after the science, and that net flatters promoting (it leaves out the costs of the
  timeline's first days). Medium's is +22k (5k)*.
- **Fewer launches, less Insight** (timelines 2 / 3). Launches: medium -82 (11)* / -66 (10)* of about 1,000, skilled -93 (11)* / -142 (15)* of
  about 1,140. Insight made: medium -17k* / -13k* of 37k / 31k, skilled -11k* / -13k* of 27k. At today's values launches fall as much and
  Insight by 7-10k.
- **Always and own choice nearly meet.** The player that chooses buys Trade Promotion almost every run. It stays a choice in that a
  never-promoter's fleets are as strong, their waves fall about as early and their Earth Tech is five times as much. They net about
  12% less than a promoter as medium and 19% less as skilled. On credits alone, promoting is simply better.
- **Skilled's gain is partly dock seats.** Skilled opens extra launch seats only while promoting. With those seats shut the gain is
  +209k (18k)* / +293k (30k)*, against +252k / +323k with them (24 seeds), so about a sixth and a tenth of it isn't Promote's.

## Why this point

- **No single change is enough.** Alone, strength, ceiling, cost and the science price each leave medium at a loss or break-even after
  the science, and none clears the bar for skilled in both timelines, always promoting. (Strength alone clears it for skilled by own choice, on 12
  seeds; medium gains nothing sure.)
- **All three without the science price** suits skilled (+130k (16k)* / +200k (26k)* after science) but leaves medium at +2k (14k) /
  +50k (19k). A cheaper Trade Promotion is what makes it pay for medium.
- **1.5% instead of 2%** clears the bar on the 48 fresh seeds, but not on the screen's 24, where skilled's timeline 2 fleet was
  -8.0 (2.3)*. On the fresh seeds 2% nets more: medium +36k (8k)* / +38k (14k), skilled +54k (14k)* /
  +52k (23k). It is the step back if 2% proves too strong.
- **3% instead of 2%** (24 seeds) gives medium another +59k (10k)* / +49k (21k) and skilled nothing sure (+62k (25k) / -26k (35k)).
  2% already pays clearly for both and is bought nearly every run, so 3% only leaves a never-promoter further behind.
- **1,000 science instead of 500** also clears the bar always promoting (48 seeds): +72k (10k)* / +90k (16k)* for medium, +185k (13k)* /
  +216k (26k)* for skilled, after science. What it loses is about the price itself; credits before the science don't differ. By the
  player's own choice (24 seeds) medium's gain is no longer sure, +49k (18k) / +49k (23k), against +100k (16k)* / +103k (17k)* at 500.
- **The demand cap alone changes nothing:** every record is identical to today's, never or always promoting, in 24 seeds a tier.
  Unpromoted levels stay at or under 50% (60% with the Broadcast Tower) and the market swings up to about 1.66 times, so they don't
  reach 100%; at today's strength promoted ones averaged about 53% when sold. Casual, which never promotes, is identical in all 24 too.

**What a player would notice:** a Promote adds about three times as much to a resting good's demand (1.5 points at 50%, from 0.5:
twice the share of a gap half as large again) and can go past 100%, launches pay about 30-50% more
than without promoting (10-25% at today's values), and Trade Promotion costs a third of the science. A good's demand can read above 100%.

**Undo first if too strong:** strength, 2% → 1.5%. It still clears the bar on fresh seeds and leaves the ceiling, which is the visible part.
Next, Trade Promotion's price, to 1,000.

## Every option read

Base commit eb3e6893, engine and players of c700f605 (screen) and b1cb63b1 (fresh); between them the Broadcast Tower's estimate began to read
the ceiling, which can change what a player builds in the screen's promoting arms with a raised ceiling. The fresh reads have it.
Command, one farm an arm ([arms.sh](arms.sh) turns an option into its `--set` and `--content-set`):

`farm-seeds --at SHA FIRST COUNT OUT timelines --timelines 3 --player T --ideology nationalist --json --knobs trade=0|2`

Each is against never promoting, timelines 2 / 3. Timeline 1, launches and credits a launch: [tables.md](tables.md).

**Screen**

24 tuning seeds (6657-6680); own-choice arms of the single changes, and "ship" (the shipped player), only the first 12:

| Player | Option | Arm | Trade Promotion bought | Promotes | Net credits | After its science | Earth Tech made | Fleet strength |
|---|---|---|---|---|---|---|---|---|
| Medium | Today | always | 4.5 / 4.5 | 14,322 / 12,834 | -23k (14k) / +3k (12k) | -113k (13k)* / -88k (12k)* | -10,416 (854)* / -10,032 (1,255)* | -10.6 (2.16)* / -7.44 (1.69)* |
| Medium | Today | own | 0.3 / 0.1 | 873 / 134 | +8k (5k) / -7k (8k) | +1k (4k) / -13k (9k) | -432 (192) / -1,114 (858) | -0.51 (0.51) / +0.60 (0.97) |
| Medium | Demand cap alone, 125% | always | 4.5 / 4.5 | 14,322 / 12,834 | -23k (14k) / +3k (12k) | -113k (13k)* / -88k (12k)* | -10,416 (854)* / -10,032 (1,255)* | -10.6 (2.16)* / -7.44 (1.69)* |
| Medium | Strength alone, 2% | always | 4.5 / 4.4 | 13,631 / 12,506 | +28k (15k) / +21k (16k) | -54k (14k)* / -61k (15k)* | -13,841 (650)* / -12,823 (1,172)* | -10.4 (2.41)* / -8.33 (1.71)* |
| Medium | Strength alone, 2% | own | 1.1 / 1.1 | 2,728 / 2,451 | +27k (12k) / +33k (23k) | +4k (14k) / +7k (20k) | -824 (1,016) / -1,854 (2,495) | +0.80 (0.91) / +3.09 (2.74) |
| Medium | Ceiling alone, 125% and cap | always | 4.5 / 4.5 | 13,577 / 12,675 | -7k (16k) / +29k (12k) | -96k (16k)* / -58k (11k)* | -13,266 (801)* / -11,364 (1,148)* | -13.8 (2.29)* / -8.93 (1.73)* |
| Medium | Ceiling alone, 125% and cap | own | 0.8 / 0.8 | 1,965 / 1,554 | +12k (10k) / +6k (17k) | -7k (10k) / -11k (18k) | -1,157 (365)* / -1,788 (3,050) | -1.07 (1.07) / +1.03 (1.88) |
| Medium | Cost alone, 2 credits + 1 energy | always | 4.4 / 4.4 | 13,936 / 12,916 | -22k (14k) / +22k (18k) | -108k (15k)* / -74k (16k)* | -10,402 (795)* / -9,430 (1,294)* | -9.72 (2.33)* / -7.85 (2.05)* |
| Medium | Cost alone, 2 credits + 1 energy | own | 0.6 / 0.4 | 1,563 / 707 | -2k (12k) / -4k (15k) | -13k (11k) / -4k (12k) | -1,332 (888) / +744 (1,942) | -0.82 (0.82) / -3.53 (2.98) |
| Medium | Trade Promotion at 500 science alone | always | 4.4 / 4.2 | 14,556 / 13,115 | +11k (14k) / +9k (17k) | -18k (13k) / -21k (16k) | -10,166 (703)* / -10,028 (1,238)* | -6.05 (2.64) / -6.28 (2.14) |
| Medium | Trade Promotion at 500 science alone | own | 0.8 / 1.2 | 2,547 / 3,421 | +2k (17k) / +21k (24k) | -7k (17k) / +7k (22k) | -465 (843) / -627 (2,720) | +0.60 (1.36) / +3.15 (1.68) |
| Medium | All three | always | 4.4 / 4.6 | 13,461 / 13,120 | +82k (13k)* / +127k (18k)* | +2k (14k) / +50k (19k) | -15,563 (717)* / -13,609 (1,182)* | -5.53 (2.50) / -3.08 (2.23) |
| Medium | All three | own | 3.9 / 3.9 | 10,800 / 9,430 | +84k (13k)* / +89k (23k)* | +5k (13k) / +8k (21k) | -13,870 (849)* / -13,063 (1,122)* | -2.32 (2.18) / -1.69 (1.59) |
| Medium | 1.5%, ceiling, cost, 500 science | always | 4.3 / 4.2 | 13,986 / 13,112 | +98k (13k)* / +119k (15k)* | +72k (13k)* / +99k (13k)* | -14,525 (781)* / -13,523 (1,204)* | -3.93 (2.03) / -0.11 (1.48) |
| Medium | **All three and 500 science** | always | 4.2 / 4.2 | 13,858 / 13,293 | +112k (12k)* / +145k (17k)* | +97k (12k)* / +128k (18k)* | -15,504 (780)* / -14,304 (1,158)* | -3.56 (2.71) / +3.26 (1.82) |
| Medium | **All three and 500 science** | own | 4.2 / 4.4 | 13,793 / 13,348 | +119k (15k)* / +169k (21k)* | +101k (15k)* / +149k (20k)* | -15,703 (699)* / -14,322 (1,088)* | -6.16 (2.28) / +1.64 (2.47) |
| Medium | **All three and 500 science** | ship | 4.2 / 4.4 | 13,785 / 13,808 | +121k (14k)* / +147k (21k)* | +99k (13k)* / +136k (20k)* | -15,350 (1,041)* / -14,177 (1,622)* | +1.05 (3.24) / -0.73 (2.31) |
| Skilled | Today | always | 4.0 / 4.6 | 15,913 / 16,908 | +44k (14k)* / +120k (18k)* | -53k (14k)* / +8k (18k) | -12,350 (594)* / -12,417 (851)* | -10.5 (2.28)* / -10.5 (2.95)* |
| Skilled | Today | own | 0.1 / 0.0 | 114 / 0 | +7k (5k) / +9k (7k) | +5k (5k) / +8k (7k) | +318 (480) / -982 (561) | -0.00 (0.23) / -0.46 (1.30) |
| Skilled | Demand cap alone, 125% | always | 4.0 / 4.6 | 15,913 / 16,908 | +44k (14k)* / +120k (18k)* | -53k (14k)* / +8k (18k) | -12,350 (594)* / -12,417 (851)* | -10.5 (2.28)* / -10.5 (2.95)* |
| Skilled | Strength alone, 2% | always | 4.0 / 4.8 | 15,363 / 17,878 | +137k (14k)* / +208k (24k)* | +41k (15k) / +97k (23k)* | -16,417 (752)* / -15,479 (745)* | -5.24 (1.93) / -3.32 (2.51) |
| Skilled | Strength alone, 2% | own | 3.6 / 3.1 | 8,002 / 8,924 | +140k (21k)* / +158k (25k)* | +61k (20k)* / +84k (23k)* | -8,944 (1,361)* / -10,625 (1,631)* | +4.15 (3.33) / +8.37 (3.39) |
| Skilled | Ceiling alone, 125% and cap | always | 4.0 / 4.9 | 15,536 / 17,061 | +128k (16k)* / +157k (24k)* | +36k (16k) / +44k (24k) | -15,022 (836)* / -13,807 (897)* | -4.19 (1.63) / -6.16 (2.85) |
| Skilled | Ceiling alone, 125% and cap | own | 2.1 / 2.2 | 3,301 / 4,346 | +43k (21k) / +51k (32k) | -2k (18k) / -6k (35k) | -1,061 (1,390) / -3,693 (2,070) | +0.74 (2.95) / -1.78 (2.60) |
| Skilled | Cost alone, 2 credits + 1 energy | always | 4.0 / 4.6 | 16,147 / 17,114 | +68k (13k)* / +142k (21k)* | -23k (14k) / +33k (21k) | -12,057 (808)* / -11,647 (914)* | -6.18 (1.68)* / -5.64 (2.89) |
| Skilled | Cost alone, 2 credits + 1 energy | own | 0.3 / 0.3 | 641 / 137 | -13k (9k) / +22k (19k) | -20k (14k) / +14k (21k) | -142 (739) / +12.6 (599) | -0.71 (1.35) / +1.26 (2.65) |
| Skilled | Trade Promotion at 500 science alone | always | 4.0 / 4.6 | 16,489 / 18,230 | +59k (13k)* / +113k (27k)* | +20k (12k) / +68k (26k) | -11,942 (698)* / -11,781 (894)* | -9.31 (2.76)* / -8.10 (2.80) |
| Skilled | Trade Promotion at 500 science alone | own | 1.8 / 2.3 | 3,664 / 6,051 | +39k (17k) / +93k (32k) | +23k (16k) / +71k (31k) | -1,224 (1,396) / -5,359 (1,534)* | -2.09 (2.69) / +5.80 (3.63) |
| Skilled | All three | always | 4.0 / 4.9 | 15,477 / 16,625 | +222k (16k)* / +311k (27k)* | +130k (16k)* / +200k (26k)* | -17,934 (677)* / -17,605 (733)* | -4.21 (2.85) / +0.59 (3.85) |
| Skilled | All three | own | 4.0 / 4.0 | 12,722 / 13,560 | +245k (17k)* / +342k (28k)* | +149k (17k)* / +250k (29k)* | -15,277 (674)* / -15,634 (765)* | +2.04 (1.72) / +13.0 (2.14)* |
| Skilled | 1.5%, ceiling, cost, 500 science | always | 4.0 / 4.7 | 16,353 / 17,721 | +195k (18k)* / +286k (25k)* | +158k (18k)* / +244k (24k)* | -17,299 (580)* / -15,795 (780)* | -7.98 (2.33)* / +2.85 (3.93) |
| Skilled | **All three and 500 science** | always | 4.0 / 4.7 | 16,579 / 16,958 | +253k (15k)* / +277k (29k)* | +216k (15k)* / +237k (28k)* | -17,461 (669)* / -17,406 (744)* | -3.89 (2.11) / +2.44 (2.99) |
| Skilled | **All three and 500 science** | own | 4.0 / 4.5 | 16,214 / 17,054 | +252k (16k)* / +314k (37k)* | +219k (16k)* / +271k (37k)* | -17,373 (664)* / -17,298 (734)* | -4.28 (2.33) / +2.90 (3.60) |
| Skilled | **All three and 500 science** | ship | 4.0 / 4.8 | 17,233 / 18,084 | +279k (28k)* / +371k (42k)* | +246k (28k)* / +324k (42k)* | -18,048 (1,074)* / -17,491 (1,161)* | -5.28 (1.99) / +4.88 (5.93) |

**Fresh seeds**

48 seeds (7495-7542):

| Player | Option | Arm | Trade Promotion bought | Promotes | Net credits | After its science | Earth Tech made | Fleet strength |
|---|---|---|---|---|---|---|---|---|
| Medium | Today | always | 4.3 / 4.5 | 13,931 / 12,996 | -24k (9k) / -6k (13k) | -117k (10k)* / -96k (13k)* | -10,308 (674)* / -10,556 (814)* | -7.77 (1.69)* / -8.20 (1.59)* |
| Medium | 1.5%, ceiling, cost, 500 science | always | 4.3 / 4.3 | 13,903 / 13,420 | +92k (9k)* / +108k (11k)* | +64k (9k)* / +90k (11k)* | -13,936 (559)* / -14,656 (657)* | -1.94 (1.90) / -0.23 (1.40) |
| Medium | 2%, ceiling, cost, 1,000 science | always | 4.2 / 4.3 | 13,701 / 13,353 | +125k (10k)* / +134k (16k)* | +72k (10k)* / +90k (16k)* | -14,958 (622)* / -15,392 (688)* | -3.43 (1.79) / +0.24 (1.56) |
| Medium | **All three and 500 science** | always | 4.2 / 4.2 | 13,820 / 13,494 | +128k (10k)* / +146k (12k)* | +108k (10k)* / +130k (12k)* | -15,219 (593)* / -15,396 (668)* | +0.33 (1.90) / +2.23 (1.68) |
| Skilled | Today | always | 4.0 / 4.6 | 15,855 / 17,229 | +59k (11k)* / +76k (13k)* | -37k (11k)* / -34k (13k) | -12,001 (694)* / -12,616 (774)* | -6.37 (1.60)* / -7.47 (1.35)* |
| Skilled | 1.5%, ceiling, cost, 500 science | always | 4.0 / 4.8 | 16,559 / 17,745 | +213k (12k)* / +259k (21k)* | +175k (13k)* / +214k (21k)* | -15,925 (605)* / -17,196 (651)* | -0.70 (1.64) / +0.76 (2.20) |
| Skilled | 2%, ceiling, cost, 1,000 science | always | 4.0 / 4.8 | 16,118 / 17,158 | +249k (13k)* / +292k (26k)* | +185k (13k)* / +216k (26k)* | -17,076 (590)* / -17,673 (632)* | -3.14 (1.95) / +1.80 (2.26) |
| Skilled | **All three and 500 science** | always | 4.0 / 4.7 | 16,546 / 17,587 | +266k (12k)* / +311k (17k)* | +229k (12k)* / +267k (17k)* | -17,211 (608)* / -17,606 (608)* | -1.50 (1.90) / +3.99 (1.93) |

24 seeds (7495-7518):

| Player | Option | Arm | Trade Promotion bought | Promotes | Net credits | After its science | Earth Tech made | Fleet strength |
|---|---|---|---|---|---|---|---|---|
| Medium | 2%, ceiling, cost, 1,000 science | own | 4.0 / 4.2 | 12,774 / 11,880 | +110k (17k)* / +102k (23k)* | +49k (18k) / +49k (23k) | -13,741 (766)* / -14,151 (937)* | -4.80 (2.86) / -2.41 (2.56) |
| Medium | 3%, ceiling, cost, 500 science | always | 4.2 / 4.1 | 13,581 / 13,362 | +200k (15k)* / +184k (17k)* | +182k (14k)* / +176k (17k)* | -15,069 (795)* / -15,106 (955)* | +3.05 (3.17) / +5.78 (2.01) |
| Medium | **All three and 500 science** | energy | 4.2 / 4.2 | 14,067 / 14,281 | +65k (18k)* / +114k (19k)* | +43k (17k) / +101k (19k)* | -14,697 (790)* / -14,703 (1,030)* | +3.75 (2.60) / +3.85 (2.20) |
| Medium | **All three and 500 science** | own | 4.1 / 4.2 | 13,706 / 12,942 | +128k (17k)* / +117k (17k)* | +100k (16k)* / +103k (17k)* | -14,040 (747)* / -14,278 (1,027)* | -3.15 (2.94) / -0.23 (2.06) |
| Skilled | 2%, ceiling, cost, 1,000 science | own | 4.0 / 4.2 | 15,416 / 15,723 | +249k (15k)* / +322k (26k)* | +179k (16k)* / +254k (27k)* | -16,536 (891)* / -17,464 (865)* | -2.77 (2.62) / +9.79 (3.06)* |
| Skilled | 3%, ceiling, cost, 500 science | always | 4.0 / 4.6 | 15,629 / 16,405 | +314k (20k)* / +297k (29k)* | +276k (20k)* / +260k (29k)* | -17,873 (894)* / -19,442 (891)* | -0.79 (2.43) / -0.70 (3.13) |
| Skilled | **All three and 500 science** | energy | 4.0 / 4.8 | 18,520 / 19,307 | +300k (19k)* / +348k (25k)* | +263k (19k)* / +303k (25k)* | -17,627 (928)* / -18,263 (797)* | +4.03 (1.94) / +7.50 (2.28)* |
| Skilled | **All three and 500 science** | own | 4.0 / 4.7 | 16,526 / 17,267 | +253k (16k)* / +309k (28k)* | +219k (17k)* / +269k (27k)* | -16,850 (866)* / -18,671 (854)* | -4.52 (2.54) / +3.97 (3.54) |

- "Own" is the shipped player with `promote_costs=1`: its estimate then charges Promote's credits and reads the demand cap.
- "Energy" adds `command_energy=1`, which charges credit commands' energy in the research estimates. It changes other research too,
  so its gain isn't Promote's alone.
- Both knobs are off in the shipped players.
- Commands' costs are counted only from the first ship class on sale, so timeline 1's net leaves out its first ~5,400 of 17,520
  days. Lean on timelines 2 and 3.
- Later timelines include what earlier ones' extra credits carried forward.

## Does the player's own estimate follow the values

Yes. Trade Promotion bought a timeline by the player's own choice (timelines 2 / 3, of about 5 launching runs; 12 seeds,
6657-6668):

| Values | Medium | Skilled |
|---|---|---|
| Today | 0.2 / 0.1 | 0.0 / 0.0 |
| Strength alone | 1.1 / 1.1 | 3.6 / 3.1 |
| Ceiling alone | 0.8 / 0.8 | 2.1 / 2.2 |
| Cost alone | 0.6 / 0.4 | 0.3 / 0.3 |
| 500 science alone | 0.8 / 1.2 | 1.8 / 2.3 |
| All three | 3.9 / 3.9 | 4.0 / 4.0 |
| Recommended | 4.0 / 4.2 | 4.0 / 4.5 |
| Recommended, shipped estimate | 4.2 / 4.4 | 4.0 / 4.8 |

The shipped estimate, which leaves out Promote's credits, does as well at the recommended point as the one that charges them.
Charging credit commands' energy as well buys no more of it. Its net gain over never promoting is lower for medium in timeline 2 (+65k
against +128k), about the same in timeline 3, higher for skilled, and lower for both in timeline 1 (*Fresh seeds*, "energy").

## What a Promote replaces

Runs a timeline, mean of timelines 2 and 3, fresh seeds 7495-7518; the change against never promoting.

| Player | Values | Promotes | Introspect | Theorize | Run Simulations | Sell Cloud Compute | Buy Power | Dream |
|---|---|---|---|---|---|---|---|---|
| Medium | today, always | 13,401 | -8,036 | -1,487 | -883 | -408 | +976 | +2,223 |
| Medium | recommended, always | 13,595 | -15,533 | -3,455 | -1,494 | -798 | +4,587 | +3,569 |
| Skilled | today, always | 16,541 | -9,600 | -5,289 | -1,406 | -97 | +1,386 | +598 |
| Skilled | recommended, always | 17,016 | -12,068 | -6,172 | -1,764 | -124 | +3,749 | -3,525 |

Mostly Introspect, then Theorize. Run Simulations loses about half its runs, but it starts from only ~3,000. Promote's own share
of commands run is about the same at both sets of values, 9% (medium) and 12% (skilled), but the new ones push out more of the
rest: medium's Introspect falls twice as far and its Theorize too, and skilled Dreams less.
All arms: [tables.md](tables.md).

## The other questions

**One good or several.** A stronger Promote doesn't bring back the one-good seller, but promoting at all narrows the lead of
several goods. Four goods' net over the better of Helium-3 alone and Circuit Boards alone, `hh-sim market` through [market.py](market.py) (40 markets of 3,000
days, 8 Arbitrage Engines, 4 Promotes a day in all):

| Launches a day | Never promoting | Promoting, today | Promoting, all three |
|---|---|---|---|
| 0.2 | 1.48 | 1.23 | 1.20 |
| 0.05 | 0.83 | 0.50 | 0.75 |

At few launches one good already wins, and by less at the new values than at today's. With 2 engines at 0.2 launches a day: 1.54, 1.11, 1.05.

**Holding launches, then selling a batch.** Mostly loses, and selling above 100% on average gains little: +10% at best (held for
100%, selling at 103%), with 33-37 launches left waiting. The best plan of any kind beats steady selling by 21% (batches of 2 begun at
100% demand, 3 Promotes a day, up to 14 loads waiting on pads), and sells at 96% on average; batches of 4 begun at 110% gain 20% and sell at 90%. At one Promote a day the best is 12%.
Today's best is also 12%. These come from a search over many plans on the same markets, so they read a little high. It needs more pads
than launches to come out, and close watching.

**What else counts on these numbers**

| Thing | At the recommended values |
|---|---|
| 2.h Big Launch (90% demand) | Becomes easy: done in timeline 1 in 24 of 24 always-promoting careers, both tiers. Today 1 of 24 (medium) and 4 of 24 (skilled). Never promoting, never. |
| Its reward's price | Sells at 100%; at 125% it adds a quarter of one full launch a run, a few thousand credits a timeline. Following the new ceiling is safe, and keeps the reward above ordinary launches. |
| Squeeze Play (2,500 Promotes in a run) | Earned in timeline 1 by every always-promoting career, today as well (3,600-5,000 a run). The new values don't change that. |
| Market Cornering | About +5% net on a promoted good, 3-7% by launch rate and Promotes. |
| Broadcast Tower's add-on | 1-2% more on top. The Tower's own nudge stops at 100% and adds 1-6%. |
| Rhetoric talent | Up to +16% (3 Promotes a day, many launches), against +23% today. |
| Fusion Accord | Multiplies Helium-3's pay ×1.5 past the ceiling, so a promoted Helium-3 launch reaches 187.5% of base at most, from 150%. Worked out, not simulated. |
| Hands-free sets | Their own programs never promote. Cap alone: identical. Strength and ceiling: same fleets and credits, but the hand-over to them comes about 118 days earlier; why wasn't traced (3 seeds, 2 timelines, not in tables.md). |

Shares in the table are from [market.py](market.py) `adds` ([tables.md](tables.md)).

**Arrival waves.** No clear move. 24 seeds (7447-7470), `--stop-won`, 8 timelines for medium and 4 for skilled: 574's kept farm of
the shipped players, which rarely promote, against the own-choice player at the recommended values. That changes the player's estimate (`promote_costs`) as well as the values.

| First Resonator win, mean timeline | Shipped | Recommended | Change |
|---|---|---|---|
| Medium | 4.17 | 3.71 | -0.46 (0.34) |
| Skilled | 2.33 | 2.38 | +0.04 (0.13) |

Waves 1 and 2 first fall in timeline 2 in every career, before and after. Wave 3 and the Resonator fall together.

## If Matt approves

A rules item sets `demand.promote_gap_share` 0.02, `demand.promote_level_max` 1.25 and `demand.max_demand` 1.25 in
`configs/baseline.json`, the four `promote_*` rows' costs in `content/commands.json` and `trade_promotion`'s cost in
`content/research.json`. It also has to see to:

- Big Launch: its goal (90%) and its reward (sold at 100%), with the texts in `content/events.json` and `content/panels.json`;
- text and labels that take 100% as the top: `launch_pads.top_price`, `launch_pads.top_price_table`, the demand tier labels;
- the players: `promote_costs=1` is optional (the shipped estimate did as well here); and the line in `docs/rulings/sim-players.md` that promoting every run weakened fleets.

## Files

[read.py](read.py) tables a folder of farms, [marks.py](marks.py) reads Big Launch and Squeeze Play, [market.py](market.py) runs
`hh-sim market`. Farm records: `C:/Code/helium-hustle-control/.conductor/kept/helium-hustle/576_promote_balance_read`.
