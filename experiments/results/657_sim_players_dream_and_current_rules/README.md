# 657: the sim players learn the weaker Dream and the other recent rules

The newest full read of the sim players. Rules unchanged (revision 291). The players: [generalist.md](../../../docs/generalist.md) and the pages it links.

What each tier does differently now:

- **Every tier, on every axis, dreams 0.6 to 0.8 times a day and builds Meditation Gardens.** At most two processors run Dream, from a third of the
  boredom cap. Before, a Nationalist dreamed 1 to 2 times a day with no Garden, and a Humanist or Rationalist was held to one processor and dreamed under 0.5.
- **No tier begins a ship whose goods can't come in time.** It shows most in casual, whose credits stranded in unfinished ships fell from about 100,000 to between 18,000 and 35,000 a timeline from the second on.
- **Loads are estimated in whole units,** as they are taken. This reads level.

What that gives:

- **Skilled:** 28 to 43 more fleet from timeline 2 on, and 27 to 42% more credits, on every axis. As a Nationalist it first wins in timeline 2 in half its careers.
- **Medium:** 20 to 47 more from timeline 2 on. **Casual:** 8 to 11 more as a Nationalist, 17 as a Humanist or Rationalist.
- **Longer runs still pay.** Retiring sooner lost fleet on both axes tried.

## How it was read

Old against new players on today's rules, paired on fresh seeds: 8975-9022 for the Nationalist (4 timelines), 8975-8998 for the other axes and the
Dream arms (3 timelines). The old players are main's at a61e9883f8, farmed at 23532220, which adds only two recorded counts; the new ones at
18dded45. "old → new", means; a star marks a paired difference past 3 SE. A career's timelines after its second win are left out: a later act cuts their
calendar short, so skilled's timeline 4 has 27 careers. Casual as a Humanist, and medium and casual as a Rationalist, weren't asked for; they are here because the changes reach them.
`read.py DIR` prints every table here from the kept files (conductor's `kept/helium-hustle/657_sim_players_dream_and_current_rules/657/`).

## The bars

New less old, paired (SE):

| Axis | Tier | Timeline | Fleet strength | Credits k |
|---|---|---|---|---|
| nationalist | skilled | 1 | +15.1 (1.32) | +184 (9.64) |
| nationalist | skilled | 2 | +28.6 (1.93) | +455 (13.6) |
| nationalist | skilled | 3 | +37.7 (1.67) | +549 (17.4) |
| nationalist | skilled | 4 | +37.9 (3.04) | +585 (19.4) |
| nationalist | medium | 1 | +9.79 (1.27) | +195 (11.4) |
| nationalist | medium | 2 | +28.4 (1.25) | +458 (16.3) |
| nationalist | medium | 3 | +34.0 (2.27) | +473 (18.9) |
| nationalist | medium | 4 | +38.1 (1.90) | +485 (16.8) |
| nationalist | casual | 1 | +2.34 (1.15) | +34.8 (6.45) |
| nationalist | casual | 2 | +7.83 (1.53) | +11.5 (5.70) |
| nationalist | casual | 3 | +9.90 (1.12) | +1.05 (4.98) |
| nationalist | casual | 4 | +10.7 (0.95) | −11.9 (4.17) (weaker, below) |
| humanist | skilled | 1 | +7.59 (2.56) | +108 (31.9) |
| humanist | skilled | 2 | +43.3 (3.17) | +400 (22.8) |
| humanist | skilled | 3 | +37.1 (3.71) | +525 (26.6) |
| humanist | medium | 1 | +4.31 (2.11) | +159 (19.8) |
| humanist | medium | 2 | +21.0 (1.98) | +286 (14.8) |
| humanist | medium | 3 | +19.5 (2.71) | +271 (25.1) |
| humanist | casual | 1 | +9.75 (1.96) | +57.2 (7.44) |
| humanist | casual | 2 | +17.5 (1.45) | +55.7 (11.5) |
| humanist | casual | 3 | +16.8 (1.72) | +26.7 (9.62) |
| rationalist | skilled | 1 | +14.3 (2.95) | +155 (30.5) |
| rationalist | skilled | 2 | +39.0 (2.88) | +373 (24.5) |
| rationalist | skilled | 3 | +42.0 (2.94) | +464 (32.3) |
| rationalist | medium | 1 | −1.85 (3.37) | +134 (29.2) |
| rationalist | medium | 2 | +39.1 (2.62) | +476 (13.5) |
| rationalist | medium | 3 | +46.7 (1.87) | +590 (23.2) |
| rationalist | casual | 1 | +9.84 (2.05) | +64.9 (6.66) |
| rationalist | casual | 2 | +17.5 (1.45) | +56.6 (11.5) |
| rationalist | casual | 3 | +16.9 (1.64) | +31.2 (8.83) |

The tiers' order, fleet strength, Nationalist, paired (SE):

| Timeline | Medium over casual | Skilled over medium |
|---|---|---|
| 1 | +39.6 (1.61) | +8.30 (1.21) |
| 2 | +68.9 (1.38) | +34.5 (1.94) |
| 3 | +71.6 (1.75) | +41.5 (2.30) |
| 4 | +72.3 (1.60) | +41.4 (2.91) |

Processors on Dream at most, skilled Humanist, against the chosen two, paired (SE):

| At most | Timeline | Dreams a day | Days a run | Fleet strength | Credits k | Waves won |
|---|---|---|---|---|---|---|
| one | 1 | −0.30 (0.02) | −859 (87.0) | −3.68 (2.38) | −74.7 (31.8) | +0.00 (0.00) |
| one | 2 | −0.31 (0.01) | −836 (57.8) | −38.8 (3.24) | −386 (26.6) | −0.83 (0.12) |
| one | 3 | −0.32 (0.01) | −747 (54.0) | −43.0 (3.44) | −494 (25.9) | −1.21 (0.16) |
| three | 1 | +0.16 (0.02) | +118 (56.2) | −6.36 (2.33) | −76.8 (9.97) | +0.00 (0.00) |
| three | 2 | +0.25 (0.01) | +444 (52.4) | −7.79 (3.30) | −107 (19.7) | −0.17 (0.12) |
| three | 3 | +0.27 (0.03) | +525 (99.1) | −14.3 (3.71) | −227 (21.9) | −0.67 (0.13) |

- **No tier is weaker, but for one cell:** casual Nationalist's credits in timeline 4, −11,900 of 669,000 (1.8%), while its fleet gains 10.7. On the tuning seeds the
  arm that added the ship rule alone took 14,000 to 15,000 credits from casual in timelines 2 and 3 (SE 6,000 and 9,000) and gave 5 and 7 fleet. A finished ship
  takes circuits or titanium the pads would have sold (the likely reason; no arm separates it). Tried against it: a dearer boredom price (+37,000 to +56,000 credits, but no fleet past the ship rule's
  and 6 less in timeline 1), daily energy from Earth, and rank 3 (both below).
- **The tiers are in order** in every timeline, by 35 and 69 fleet or more from timeline 2 on.
- **Two Dreams at most is the best count for a skilled Humanist** in every timeline read. One fewer shortens runs by 750 to 860 days; one more lengthens them by up to 525, but costs
  more energy and work than the days earn.

### How Dream reads for a Humanist against the others

Almost the same. A skilled Humanist dreams 0.73 to 0.74 times a day with 2.5 to 3.5 Gardens and runs 3,700 to 5,080 days; a Nationalist 0.73 to 0.81 with 2.7 to 4.4 and 3,730 to
5,280; a Rationalist 0.68 to 0.75 with 3.0 to 3.1 and 3,560 to 4,950. The Humanist plays to rank 3, where Dream gains 15%, which doesn't show in the length of its runs.

## The tables

### Play

Days a run leave out the timeline's last, which the arrival cuts. Dreams and processors are over the days played; Gardens are the most owned at once, a mean over the runs.

| Axis | Tier | Timeline | Careers | Days a run | Runs | Dreams a day | Dream and Theorize processors | Gardens at once | Introspect processors |
|---|---|---|---|---|---|---|---|---|---|
| nationalist | skilled | 1 | 48 | 3,640 → 3,728 | 5.00 → 5.00 | 1.47 → 0.73* | 1.66 → 0.92* | 0.00 → 2.66* | 2.09 → 2.18* |
| nationalist | skilled | 2 | 48 | 5,206 → 4,853* | 4.00 → 4.23* | 1.86 → 0.76* | 2.13 → 1.05* | 0.00 → 3.28* | 2.25 → 2.39* |
| nationalist | skilled | 3 | 48 | 5,741 → 5,237* | 4.00 → 4.21* | 1.93 → 0.80* | 2.23 → 1.10* | 0.00 → 4.28* | 2.25 → 2.47* |
| nationalist | skilled | 4 | 27 | 5,674 → 5,282* | 4.00 → 4.11 | 1.93 → 0.81* | 2.22 → 1.12* | 0.00 → 4.42* | 2.26 → 2.49* |
| nationalist | medium | 1 | 48 | 3,755 → 3,838 | 4.98 → 5.02 | 1.62 → 0.71* | 1.96 → 1.10* | 0.00 → 2.53* | 1.38 → 1.60* |
| nationalist | medium | 2 | 48 | 5,568 → 4,963* | 4.00 → 4.15 | 1.90 → 0.73* | 2.49 → 1.43* | 0.00 → 3.39* | 1.50 → 1.59* |
| nationalist | medium | 3 | 48 | 5,785 → 5,439* | 4.00 → 4.08 | 1.94 → 0.80* | 2.53 → 1.49* | 0.00 → 4.13* | 1.52 → 1.55 |
| nationalist | medium | 4 | 48 | 5,937 → 5,621* | 4.02 → 4.02 | 1.99 → 0.80* | 2.58 → 1.50* | 0.00 → 4.56* | 1.50 → 1.52 |
| nationalist | casual | 1 | 48 | 2,588 → 2,683* | 5.29 → 5.12 | 0.98 → 0.59* | 1.36 → 0.95* | 0.00 → 1.80* | 0.94 → 0.94 |
| nationalist | casual | 2 | 48 | 4,187 → 4,164 | 4.08 → 4.62* | 1.36 → 0.67* | 2.15 → 1.51* | 0.00 → 2.15* | 0.92 → 0.91 |
| nationalist | casual | 3 | 48 | 4,292 → 4,222* | 4.04 → 4.58* | 1.41 → 0.69* | 2.23 → 1.54* | 0.00 → 2.17* | 0.92 → 0.91* |
| nationalist | casual | 4 | 48 | 4,299 → 4,234 | 4.00 → 4.60* | 1.42 → 0.68* | 2.23 → 1.53* | 0.00 → 2.12* | 0.92 → 0.91* |
| humanist | skilled | 1 | 24 | 2,795 → 3,696* | 5.04 → 5.00 | 0.44 → 0.74* | 0.76 → 1.04* | 2.11 → 2.51* | 2.23 → 2.20 |
| humanist | skilled | 2 | 24 | 4,227 → 5,002* | 4.33 → 4.08 | 0.46 → 0.73* | 1.17 → 1.42* | 2.71 → 3.43* | 2.32 → 2.30 |
| humanist | skilled | 3 | 24 | 4,463 → 5,080* | 4.96 → 4.04* | 0.45 → 0.74* | 1.14 → 1.44* | 2.46 → 3.45* | 2.43 → 2.52* |
| humanist | medium | 1 | 24 | 2,851 → 3,693* | 5.08 → 4.92 | 0.42 → 0.72* | 1.03 → 1.31* | 2.05 → 2.52* | 1.43 → 1.54* |
| humanist | medium | 2 | 24 | 4,180 → 5,063* | 4.17 → 4.17 | 0.43 → 0.72* | 1.66 → 1.83* | 2.85 → 3.42* | 1.56 → 1.55 |
| humanist | medium | 3 | 24 | 4,254 → 5,261* | 4.12 → 4.17 | 0.45 → 0.78* | 1.62 → 1.91* | 2.86 → 3.62* | 1.57 → 1.58 |
| humanist | casual | 1 | 24 | 2,454 → 2,665* | 6.00 → 5.17* | 0.26 → 0.57* | 0.64 → 0.92* | 1.14 → 1.80* | 0.93 → 0.94 |
| humanist | casual | 2 | 24 | 3,034 → 4,162* | 5.08 → 4.96 | 0.31 → 0.66* | 1.14 → 1.53* | 1.95 → 1.99 | 0.91 → 0.91 |
| humanist | casual | 3 | 24 | 3,174 → 4,195* | 5.04 → 4.79 | 0.32 → 0.69* | 1.25 → 1.58* | 1.89 → 2.08 | 0.91 → 0.91 |
| rationalist | skilled | 1 | 24 | 2,819 → 3,559* | 5.21 → 5.00 | 0.42 → 0.68* | 0.76 → 1.02* | 2.18 → 3.00* | 2.19 → 2.19 |
| rationalist | skilled | 2 | 24 | 4,224 → 4,952* | 4.71 → 4.75 | 0.45 → 0.75* | 1.09 → 1.30* | 2.73 → 2.97 | 2.23 → 2.20 |
| rationalist | skilled | 3 | 24 | 4,390 → 4,931* | 5.00 → 4.62* | 0.44 → 0.74* | 0.99 → 1.28* | 2.62 → 3.07* | 2.37 → 2.40 |
| rationalist | medium | 1 | 24 | 2,791 → 3,740* | 5.12 → 5.04 | 0.40 → 0.70* | 0.98 → 1.30* | 2.17 → 2.48 | 1.43 → 1.51* |
| rationalist | medium | 2 | 24 | 4,209 → 4,958* | 4.79 → 4.38* | 0.41 → 0.73* | 1.37 → 1.52* | 2.74 → 3.24* | 1.50 → 1.56* |
| rationalist | medium | 3 | 24 | 4,243 → 4,999* | 4.67 → 4.00* | 0.43 → 0.76* | 1.35 → 1.57* | 2.83 → 3.58* | 1.51 → 1.63* |
| rationalist | casual | 1 | 24 | 2,469 → 2,682* | 6.00 → 5.08* | 0.26 → 0.59* | 0.65 → 0.95* | 1.13 → 1.87* | 0.94 → 0.94 |
| rationalist | casual | 2 | 24 | 3,034 → 4,152* | 5.08 → 4.96 | 0.31 → 0.66* | 1.14 → 1.54* | 1.94 → 1.94 | 0.91 → 0.91 |
| rationalist | casual | 3 | 24 | 3,170 → 4,195* | 5.04 → 4.79 | 0.32 → 0.69* | 1.25 → 1.59* | 1.91 → 2.06 | 0.91 → 0.91 |

### Credits, Insight, talents, Earth Tech

| Axis | Tier | Timeline | Careers | Credits k | Insight made | Insight kept | Talent points | Earth Tech made |
|---|---|---|---|---|---|---|---|---|
| nationalist | skilled | 1 | 48 | 673 → 857* | 31,078 → 32,312* | 22,041 → 22,366 | 8.00 → 8.00 | 11,151 → 10,581 |
| nationalist | skilled | 2 | 48 | 1,316 → 1,771* | 54,270 → 57,179* | 33,022 → 33,021 | 9.00 → 9.00 | 5,374 → 4,820* |
| nationalist | skilled | 3 | 48 | 1,378 → 1,927* | 52,787 → 60,458* | 33,238 → 35,653* | 9.25 → 9.65* | 5,364 → 3,816* |
| nationalist | skilled | 4 | 27 | 1,386 → 1,971* | 54,287 → 61,202* | 33,690 → 35,977* | 9.37 → 9.89* | 5,013 → 3,719* |
| nationalist | medium | 1 | 48 | 693 → 889* | 20,440 → 23,589* | 15,826 → 17,598* | 7.06 → 7.60* | 12,192 → 12,514 |
| nationalist | medium | 2 | 48 | 1,240 → 1,697* | 30,956 → 33,189* | 23,724 → 24,409* | 8.02 → 8.21 | 6,692 → 7,622* |
| nationalist | medium | 3 | 48 | 1,261 → 1,733* | 32,700 → 37,016* | 25,015 → 27,790* | 8.94 → 9.00 | 5,492 → 5,827 |
| nationalist | medium | 4 | 48 | 1,242 → 1,727* | 32,904 → 35,670* | 25,399 → 27,099* | 8.96 → 9.00 | 5,345 → 6,363* |
| nationalist | casual | 1 | 48 | 382 → 417* | 11,007 → 11,841* | 11,007 → 11,841* | 6.54 → 6.83* | 26,625 → 30,033* |
| nationalist | casual | 2 | 48 | 615 → 627 | 16,323 → 15,780* | 16,323 → 15,780* | 7.73 → 7.44* | 26,335 → 31,736* |
| nationalist | casual | 3 | 48 | 655 → 656 | 16,704 → 15,862* | 16,704 → 15,862* | 8.00 → 7.98 | 28,098 → 31,645* |
| nationalist | casual | 4 | 48 | 669 → 657 | 16,716 → 15,790* | 16,716 → 15,790* | 8.00 → 7.96 | 28,269 → 31,986* |
| humanist | skilled | 1 | 24 | 793 → 901* | 29,393 → 32,590* | 19,833 → 22,236* | 8.00 → 7.96 | 10,858 → 10,624 |
| humanist | skilled | 2 | 24 | 1,373 → 1,772* | 43,189 → 51,015* | 28,883 → 30,701* | 9.00 → 9.00 | 5,512 → 3,873* |
| humanist | skilled | 3 | 24 | 1,471 → 1,996* | 53,770 → 64,518* | 32,863 → 36,158* | 9.00 → 9.42* | 4,998 → 3,018* |
| humanist | medium | 1 | 24 | 732 → 891* | 18,731 → 22,756* | 13,968 → 17,033* | 7.04 → 7.54* | 11,972 → 12,436 |
| humanist | medium | 2 | 24 | 1,281 → 1,567* | 29,004 → 33,375* | 21,715 → 24,669* | 8.00 → 8.50* | 10,303 → 8,042* |
| humanist | medium | 3 | 24 | 1,321 → 1,591* | 29,911 → 36,742* | 22,515 → 27,444* | 8.08 → 9.00* | 9,829 → 6,475* |
| humanist | casual | 1 | 24 | 356 → 413* | 9,907 → 11,709* | 9,907 → 11,709* | 6.00 → 6.79* | 25,609 → 30,636* |
| humanist | casual | 2 | 24 | 576 → 632* | 14,722 → 15,936* | 14,722 → 15,936* | 7.00 → 7.58* | 32,413 → 34,270 |
| humanist | casual | 3 | 24 | 627 → 654 | 15,059 → 15,984* | 15,059 → 15,984* | 7.46 → 8.00* | 33,117 → 35,734* |
| rationalist | skilled | 1 | 24 | 731 → 886* | 26,638 → 31,537* | 18,919 → 21,891* | 7.83 → 7.96 | 15,748 → 13,797 |
| rationalist | skilled | 2 | 24 | 1,368 → 1,742* | 38,916 → 44,214* | 27,121 → 28,260* | 9.00 → 9.00 | 31,033 → 43,948* |
| rationalist | skilled | 3 | 24 | 1,566 → 2,030* | 48,592 → 56,311* | 31,037 → 33,042* | 9.00 → 9.00 | 35,776 → 41,824* |
| rationalist | medium | 1 | 24 | 751 → 885* | 17,810 → 21,731* | 13,318 → 16,697* | 7.00 → 7.29* | 22,496 → 16,686* |
| rationalist | medium | 2 | 24 | 1,308 → 1,784* | 25,915 → 31,504* | 20,004 → 23,157* | 8.00 → 8.04 | 37,501 → 50,990* |
| rationalist | medium | 3 | 24 | 1,374 → 1,964* | 27,014 → 38,554* | 20,909 → 27,785* | 8.12 → 9.00* | 38,330 → 49,168* |
| rationalist | casual | 1 | 24 | 355 → 420* | 9,910 → 11,891* | 9,910 → 11,891* | 6.00 → 6.88* | 25,616 → 29,900* |
| rationalist | casual | 2 | 24 | 576 → 632* | 14,710 → 15,914* | 14,710 → 15,914* | 7.00 → 7.54* | 32,363 → 33,903 |
| rationalist | casual | 3 | 24 | 626 → 658* | 15,065 → 15,986* | 15,065 → 15,986* | 7.46 → 8.00* | 33,227 → 35,188 |

### Fleet strength in its three parts

Waves won are a readout.

| Axis | Tier | Timeline | Careers | Fleet at wave 1 | The player's own ships | Earth's yards | What launches and Drydocks add | Waves won |
|---|---|---|---|---|---|---|---|---|
| nationalist | skilled | 1 | 48 | 136 → 151* | 35.2 → 43.3* | 59.7 → 61.4* | 41.0 → 46.3* | 0.00 → 0.04 |
| nationalist | skilled | 2 | 48 | 209 → 237* | 75.2 → 95.3* | 66.8 → 66.5 | 66.8 → 75.7* | 1.75 → 2.50* |
| nationalist | skilled | 3 | 48 | 213 → 251* | 72.9 → 102* | 70.5 → 69.1 | 69.6 → 79.9* | 1.88 → 2.83* |
| nationalist | skilled | 4 | 27 | 214 → 252* | 73.7 → 102* | 69.9 → 69.5 | 70.4 → 80.4* | 1.85 → 2.81* |
| nationalist | medium | 1 | 48 | 133 → 143* | 30.5 → 34.5* | 60.7 → 61.1 | 41.7 → 47.1* | 0.00 → 0.00 |
| nationalist | medium | 2 | 48 | 174 → 203* | 44.5 → 62.0* | 68.0 → 67.4 | 61.9 → 73.5* | 0.88 → 1.54* |
| nationalist | medium | 3 | 48 | 175 → 209* | 43.5 → 60.3* | 69.1 → 70.6* | 62.6 → 78.3* | 0.90 → 1.81* |
| nationalist | medium | 4 | 48 | 173 → 211* | 41.1 → 59.9* | 69.1 → 71.8* | 62.5 → 79.0* | 0.92 → 1.85* |
| nationalist | casual | 1 | 48 | 101 → 103 | 8.92 → 10.0 | 63.4 → 63.2 | 28.4 → 29.9* | 0.00 → 0.00 |
| nationalist | casual | 2 | 48 | 126 → 134* | 12.7 → 19.1* | 70.2 → 69.7 | 43.2 → 45.1* | 0.00 → 0.00 |
| nationalist | casual | 3 | 48 | 128 → 138* | 12.4 → 18.6* | 70.1 → 70.5 | 45.1 → 48.4* | 0.00 → 0.00 |
| nationalist | casual | 4 | 48 | 128 → 138* | 11.4 → 18.3* | 69.8 → 70.7 | 46.5 → 49.5* | 0.00 → 0.00 |
| humanist | skilled | 1 | 24 | 138 → 146 | 35.2 → 39.1 | 61.5 → 60.9 | 41.4 → 45.8* | 0.00 → 0.00 |
| humanist | skilled | 2 | 24 | 162 → 205* | 41.2 → 85.0* | 57.5 → 54.5* | 63.3 → 65.8* | 0.12 → 1.00* |
| humanist | skilled | 3 | 24 | 188 → 225* | 62.9 → 101* | 58.2 → 54.6* | 66.7 → 69.0* | 0.79 → 1.71* |
| humanist | medium | 1 | 24 | 131 → 136 | 28.0 → 29.3 | 61.7 → 60.7 | 41.7 → 45.7* | 0.00 → 0.00 |
| humanist | medium | 2 | 24 | 156 → 177* | 38.9 → 57.9* | 58.1 → 55.6* | 58.8 → 63.3* | 0.04 → 0.54* |
| humanist | medium | 3 | 24 | 160 → 179* | 40.0 → 58.2* | 58.3 → 56.1* | 61.7 → 65.2* | 0.08 → 0.58* |
| humanist | casual | 1 | 24 | 92.6 → 102* | 5.52 → 10.1* | 60.8 → 62.9 | 26.3 → 29.4* | 0.00 → 0.00 |
| humanist | casual | 2 | 24 | 103 → 121* | 10.2 → 21.3* | 56.7 → 57.1 | 36.1 → 42.1* | 0.00 → 0.00 |
| humanist | casual | 3 | 24 | 106 → 123* | 9.91 → 19.1* | 57.0 → 58.8 | 39.3 → 45.1* | 0.00 → 0.00 |
| rationalist | skilled | 1 | 24 | 126 → 140* | 23.7 → 32.9* | 62.0 → 61.0 | 40.3 → 46.4* | 0.00 → 0.00 |
| rationalist | skilled | 2 | 24 | 176 → 215* | 57.6 → 95.7* | 58.1 → 54.9* | 60.4 → 64.6* | 0.42 → 1.17* |
| rationalist | skilled | 3 | 24 | 197 → 240* | 73.4 → 116* | 58.8 → 55.6* | 65.2 → 67.5 | 1.00 → 2.00* |
| rationalist | medium | 1 | 24 | 131 → 129 | 26.6 → 22.8 | 61.9 → 60.1* | 42.3 → 46.0 | 0.00 → 0.00 |
| rationalist | medium | 2 | 24 | 157 → 196* | 39.6 → 75.6* | 58.8 → 55.5* | 58.6 → 65.0* | 0.08 → 1.00* |
| rationalist | medium | 3 | 24 | 164 → 211* | 44.1 → 84.7* | 58.7 → 57.1* | 61.4 → 69.2* | 0.21 → 1.21* |
| rationalist | casual | 1 | 24 | 93.1 → 103* | 5.52 → 9.66 | 61.1 → 63.3 | 26.4 → 29.9* | 0.00 → 0.00 |
| rationalist | casual | 2 | 24 | 103 → 121* | 10.2 → 20.9* | 56.7 → 57.3 | 36.1 → 42.4* | 0.00 → 0.00 |
| rationalist | casual | 3 | 24 | 106 → 123* | 9.91 → 19.9* | 57.1 → 58.4 | 39.2 → 44.8* | 0.00 → 0.00 |

### Everything else that moved

| Measure | Moved past 3 SE in, of 30 timelines read | Where it moved furthest in SEs |
|---|---|---|
| days a Data Center was short | 30 | casual nationalist, timeline 3: 56.6 → 27.4 |
| wave 1 ratio | 27 | medium rationalist, timeline 3: 0.96 → 1.34 |
| own ships | 26 | medium rationalist, timeline 3: 4.58 → 8.50 |
| days a building was short | 26 | medium nationalist, timeline 2: 3,667 → 1,693 |
| unfinished ships k | 24 | casual nationalist, timeline 4: 105 → 17.5 |
| projects completed | 24 | medium rationalist, timeline 3: 12.7 → 17.8 |
| net credits k | 23 | medium rationalist, timeline 2: 683 → 893 |
| launches | 22 | skilled nationalist, timeline 2: 903 → 1,125 |
| launch bonus | 22 | skilled nationalist, timeline 2: 2.09 → 2.34 |
| research done | 22 | skilled rationalist, timeline 3: 48.6 → 54.9 |
| Promotes | 20 | medium nationalist, timeline 3: 10,592 → 14,560 |
| mix % | 20 | medium nationalist, timeline 4: 90.0 → 92.5 |
| science sent to Earth k | 20 | medium rationalist, timeline 2: 37.5 → 51.0 |
| command credits k | 18 | medium nationalist, timeline 4: 14.6 → 19.1 |
| alert % | 18 | medium nationalist, timeline 1: 78.8 → 79.7 |
| Insight to ATLAS | 18 | medium rationalist, timeline 2: 5,911 → 8,347 |
| Earth's ships | 17 | medium nationalist, timeline 2: 17.0 → 18.0 |
| science made k | 14 | medium rationalist, timeline 3: 85.2 → 107 |
| intel rank | 12 | medium rationalist, timeline 3: 5.58 → 3.92 |
| rows: Aerospace | 12 | medium rationalist, timeline 3: 5.00 → 5.96 |
| wave 2 ratio | 12 | skilled nationalist, timeline 3: 1.12 → 1.46 |
| Earth Tech rows | 11 | medium rationalist, timeline 3: 12.0 → 13.0 |
| science from labs k | 11 | medium rationalist, timeline 3: 50.4 → 57.7 |
| science on research k | 9 | skilled humanist, timeline 3: 48.5 → 55.5 |
| drydocks | 8 | medium nationalist, timeline 3: 0.50 → 1.00 |
| wave 1 at even or better | 6 | skilled humanist, timeline 2: 0.12 → 0.96 |
| rows: Industry | 3 | medium nationalist, timeline 4: 4.00 → 4.73 |
| rows: Society | 3 | medium nationalist, timeline 4: 3.00 → 3.83 |
| wave 3 ratio | 3 | skilled nationalist, timeline 3: 0.63 → 1.15 |
| timeline won | 3 | skilled nationalist, timeline 3: 0.02 → 0.83 |
| first launch day | 2 | medium rationalist, timeline 3: 44.1 → 51.8 |

## Balance suggestions

Suggestions only (Matt, Jan 1): nothing here is changed. Strongest first.

1. **Own ships cheaper: `projects.ship_price_mult` 1.5 → 1.3.** 608 set the price so that about half of medium careers first win by timeline 4. Today 2 of 48 do (no old
   medium player did): wave 1 has grown 1.3 times since (625) and intel ranks about 4% (654). Read on the tuning seeds (`farm/ships_*.json`, 24 careers, Nationalist):

   | Price | Medium first wins in timeline 3 / 4 / not by 4 | Skilled first wins in timeline 2 / 3 / not by 3 | Medium's fleet, timelines 1 / 2 / 3 |
   |---|---|---|---|
   | ×1.5, today | 0 / 0 (1 and 1 of 48 on the fresh seeds) | 11 / 10 / 3 | 141 / 203 / 213 |
   | ×1.3 | 9 / 3 / 12 | 21 / 3 / 0 | +9 / +8 / +14 |
   | ×1.1 | 16 / 5 / 3 | 24 / 0 / 0 | +17 / +19 / +27 |

   Weak play ruled out: these players gained 28 to 38 fleet here, and the other talent orders, ranks, Earth Tech steering and Dream counts all read level or worse.
   **Sure** of the size for medium, to about 0.1. Timeline 1's wave 1, which under 1 skilled career in 20 should win, is won by none of 24 at ×1.3 and by 8 at ×1.1, so 1.3 is about as low as it can go.
2. **Alert for every axis: `concern_per_rank` from the Nationalist's 0.3653 alone to about 0.18 a day for the Humanist's and the Rationalist's ranks too.** Skilled as a Nationalist first wins by timeline 3 in
   43 of 48 careers, as a Humanist in 1 of 24, as a Rationalist in 1 of 24. They earn as much (1,742,000 to 2,030,000 credits against 1,771,000 to 1,927,000); Earth's yards
   send 55 of strength against their 67 to 69. It should close part of the gap: the yards are 12 to 14 of an 11 to 32 fleet difference. Weak play: the ranks the Humanist and the Rationalist play to were tried on both sides (part 2), and two Dreams
   against one or three. **Sure** of the gap, not of the value: no arm read it.
3. **A way for casual to grow: each timeline that ends with wave 1 unbeaten makes the next one's wave 1 about 5% weaker, shown where its strength is.** Casual's fleet stops at 138 from timeline 3 on, 0.87 of an even
   fight (0.99 at best, in 144 timelines from the second on), so no casual career ever beats wave 1, where the design has one win the timeline by about its eighth. At 5% a timeline from the first, casual's first wave 1 would come about timeline 4 or 5, and medium and skilled, who beat it in timeline 2, would hardly feel it.
   Cheaper ships barely help a player with 19 of 138 in ships of its own. Weak play: casual was given daily energy, what a maker saves, rank 3 and a dearer boredom price, each level or worse once its ships were fixed.
   **Sure** of the plateau; the size is arithmetic, not a read.
4. **The Laser Uplink worth its price: back to 2 Earth Tech a day (1 since 613).** Never building it cost skilled nothing that shows (part 2's row), at 6,000 credits, 400 circuits and 8,000 energy. Weak play: it is funded as soon as its
   estimate pays, and every arm but this one builds it. **Fairly sure** it does nothing now; whether 2 is enough wasn't read.

## The parts, read separately

Seeds 7815-7838 (spent), 24 careers an arm, 3 timelines. Fleet strength against the row's other side, timelines 1 / 2 / 3; SE 1.5 to 3.5 for skilled, about 1.5 for casual.
Each row changes one thing, on the tree of its time.

| Part | Player | Fleet, timelines 1 / 2 / 3 | Kept |
|---|---|---|---|
| Dream for every axis, two at most, a Garden before a Dome, against the old player | skilled Nationalist | +10 / +31 / +43 | yes |
| the same | medium Nationalist | +9 / +28 / +41 | yes |
| the same | casual Nationalist | +3 / +3 / +2 | yes |
| At most two Dreams, against one | skilled Humanist | −1 / +46 / +37 | two |
| At most three, against two | skilled Nationalist | −4 / −13 / −27 | two |
| At most eight, against two | skilled Humanist | −6 / −33 / −47 | two |
| At most one, against two | casual Nationalist | −9 / −17 / −9 | two |
| Starting at 15% of the cap, against 33% | skilled Nationalist; Humanist | −4 / −11 / −14; +3 / −5 / −15 | 33% |
| Starting at 60% | skilled Nationalist; Humanist | +1 / −44 / −35; 0 / −35 / −38 | 33% |
| Retiring by hand at 75% of the cap | skilled Nationalist; Humanist | −23 / −23 / −15; −20 / +2 / −12 | never |
| Boredom priced at half | skilled Nationalist | −11 / −25 / −12 | as it was |
| Boredom priced half again dearer | skilled; casual | −7 / −19 / −18; −3 / +8 / +8 | as it was: with the next row it adds nothing to casual |
| No ship begun whose goods can't come in time | casual | +1 / +5 / +7 | yes |
| the same | medium; skilled | −2 / −1 / +2; +2 / +3 / 0 | yes |
| More makers of the good a paid ship waits on, and a higher daily rate | casual; medium; skilled | −1 / +2 / +1; +1 / −2 / 0; −3 / −2 / −3 | no: skilled earned 169,000 credits less in timeline 2 |
| Loads estimated in whole units | skilled Nationalist | −3 / +2 / −3 | yes, as the rule is |
| Casual given medium's daily energy; what a maker saves; rank 3 | casual | 0 / +1 / +1; −6 / −5 / −2; −3 / −6 / −6 | no |

## Part 2: the other changes since 601

| Change | What the players do now | Right? | Changed |
|---|---|---|---|
| 635: stronger talents | Skilled takes War Footing second, then the Rhetoric and Logistics ends; medium and casual the plain order. Golden Words early, Lean Grid, Launch Day and the Humanist's Lucid Dreams were each moved forward for skilled: −8 / −28 / −34, 0 / −12 / −18, −7 / −18 / −22 and −7 / −11 / −35. Medium's two: within 1 to 2 SE. | yes | nothing |
| 635: what a talent point returns (`POINT_RETURNS`, 6%) | At 3% skilled loses 16 and 26 fleet in timelines 2 and 3; at 12% +5 and −11. Medium moves under 3 SE either way. | yes | nothing |
| 635: ideology starts Act 2 at 0 | No plan counts on a carried score: a run funds to its rank from what it has. The Humanist's rank 3 against none: −2 / −13 / +3 fleet, but 44,000 to 150,000 more credits; against rank 5: 0 / −8 / +3. The Rationalist's 5 against 3: 0 / +10 / +19. | yes; the Humanist's rank 3 is mixed (timeline 2's 13 is over 4 SE), kept for the credits | nothing |
| 625: own ships follow Earth Tech | The first class opens about 2165; until then credits go to the base. Skilled steers Aerospace to the Mass Driver, then Industry. Industry alone: −2 / +4 / −2; Industry and Aerospace: −1 / −2 / −5. But any open class was begun, whether or not its goods could come: casual ended 19 to 21 timelines in 24 with a Cutter paid in credits and short of propellant. | steering yes, choosing no | a class is begun only when its goods can come in time |
| 608, 634, 654: scouts stay, fly a table, finer ranks | Nothing reads a scout's flight, its leaving or a rank's size. The one intel number is the Swarm Jammer's worth (`FLAG_STRENGTH`), far along Fringe's track, of which no career reached even the first row. | yes | nothing |
| 613, 641: the Foundation Grant's energy, 6,000 | Funded first in every timeline (Matt, 538). Done in every career of the final read: 2124 to 2125 in timeline 1 (casual to 2134), 2122 to 2125 later. The runs it speeds come after it, and nothing else waits on that much energy so early. | yes, as ruled | nothing |
| 613: the Laser Uplink's energy, 8,000 | Skilled completes it in 44 of 48 first timelines (about 2171) and in every later one (2156 to 2159), casual in nearly every later one (about 2179). Medium pays some of its credits and never its energy: none done. For skilled, never funding it reads −3 / −1 / +2 fleet and −33,000 / −24,000 / +26,000 credits, each about 2 SE or less. | level: the base gives up nothing that shows and gains nothing | nothing |
| 627: no speculators before the third launch | No engine in any timeline's first run, in 576 timelines: an engine is priced by the crowd it meets, and there is none. | yes | nothing |
| 651: loads in whole units | Two estimates lost the fraction: the load lines counted part of a unit on hand as a load, and the load research's worth kept its fraction. The pads' own estimate already used the engine's load, the Axiom's ×1.1 in it. | no | both round down |
| 652: Dream | above | no | above |
| 606: Earth's science comes last | 606 itself taught the players this: no research waits on the slider. | yes | nothing |
| 612: no time limit, timeline 1's wave grows each time | Nothing plays for a reinforcement. | yes | nothing |
| 613: the Power Export Treaty sells before projects | No career, old or new, completed the Treaty, so the order never comes up. | yes | nothing |
| 614: a program's energy reads like the panel | The players write no line that reads energy. | yes | nothing |
| 608: own ships cost 26% less | Read live from the price. | yes | nothing |
| 615 to 645, others | Text, story, saves and program editing; none changes best play. | yes | nothing |
