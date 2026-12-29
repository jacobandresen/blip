# How much fun is a game?

The playtest bots measure what research on player enjoyment says a bot can see. `fun.rs` beside this file takes the
measures, `tools/fun_report.mjs` scores them, and CI fails a pull request that makes a game less fun.

## The measures

| Measure | Weight | Asks | Taken from | Source |
|---|---|---|---|---|
| Skill | 3 | does playing well beat playing randomly? | `log10(bot score / random score) / 2`, 0..1; random is `BLIP_BOT_FUZZ`, averaged over all seeds | Nielsen et al. 2015; Liu et al. 2017 |
| Close calls | 2 | do dangers come close, and can they be dodged? | `(near misses + 1) / (near misses + hits + 2)`, from hit boxes within 16 px (`blip::bot::near`), at a person's reaction time: the bot lets little come near | Isaksen et al. 2015; Clark et al. 2009 |
| Busy | 1 | is there something to do? | 1 - the share of time in stretches over 2 s with the controls untouched | IJsselsteijn et al.; Roohi et al. 2021 |
| Variety | 1 | does the game send the player around? | entropy of the player's position over an 8 x 8 grid | Yannakakis & Hallam 2007 |
| Calm | 1 | are lives lost one at a time? | `(deaths - quick deaths + 1) / (deaths + 1)`; quick is within 10 s of the last | Pedersen et al. 2010 |
| Difficulty | 1 | can a person survive it? | deaths a minute at 250 ms reaction time (`BLIP_BOT_REACT`): 1 up to 3, 0 at 30 | Isaksen et al. 2015 |

Skill counts only when random play got into the game the bots play (a level in its runs), not another one chosen at the
title. Close calls need a bot that reports hit boxes, from the same named source as the game's collision code. Calm and
difficulty count only where a life can be lost. Levels with twice a game's death rate, and 3 or more deaths, are listed
as spikes.

`fun = the weighted mean of the measures a game has`, 0.00 to 1.00, per seed; a game's fun is the mean over its seeds. It
compares a game with itself over time, never with another game: simplicity and nostalgia are fun no bot can see, and
Rally scores lowest.

## The gate

`fun_report.mjs --against base.json` plays base and head on the same seeds and fails a game when any of these gets worse
by more than its limit and by more than twice the change's standard error. The raw signals are checked too because the
weighted score dilutes them: a bug that tripled Raider's hits cost it 0.04.

| Check | Fails when |
|---|---|
| the fun score | it falls by more than 0.05 |
| the bot's score | it falls by more than 10 % |
| hits a minute | it rises by more than 1 |
| dead time | it rises by more than 5 % of the run |
| variety | it falls by more than 0.05 |
| deaths a minute at a person's reaction time | it rises by more than 0.5 |

`.github/workflows/fun.yml` runs it for the games a pull request changes. A change meant to lose some says why in its
description and is merged by an admin past the check.

## What works

- Reward skill, not luck: streaks random play never builds raise fun most; rewards it stumbles into lower it.
- Remove unfair hits first: look at a hit's frame (`BLIP_BOT_NEAR=<dir>`) before tuning anything.
- Tuning opponents has not helped.
- A bot change is a measure change.

## References

Only open-access work is cited: each reference links to a free copy, then to the published version.

- Booth, M. (2009). *The AI Systems of Left 4 Dead.* Invited talk, AIIDE 2009, Stanford. Open access: <https://cdn.fastly.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf>
- Browne, C., & Maire, F. (2010). Evolutionary game design. *IEEE Transactions on Computational Intelligence and AI in Games*, 2(1). Open access: <https://cris.maastrichtuniversity.nl/en/publications/c53c0467-e476-4be8-8373-4f7f0aa6ac75> (published: <https://doi.org/10.1109/TCIAIG.2010.2041928>)
- Clark, L., Lawrence, A. J., Astley-Jones, F., & Gray, N. (2009). Gambling near-misses enhance motivation to gamble and recruit win-related brain circuitry. *Neuron*, 61, 481–490. Open access: <https://pmc.ncbi.nlm.nih.gov/articles/PMC2658737/> (published: <https://doi.org/10.1016/j.neuron.2008.12.031>)
- IJsselsteijn, W. A., de Kort, Y. A. W., & Poels, K. *The Game Experience Questionnaire.* Technische Universiteit Eindhoven. Open access: <https://research.tue.nl/en/publications/the-game-experience-questionnaire>
- Isaksen, A., Gopstein, D., & Nealen, A. (2015). Exploring game space using survival analysis. *FDG 2015*. Open access: <http://www.fdg2015.org/papers/fdg2015_paper_02.pdf>
- Johnson, D., Gardner, M. J., & Perry, R. (2018). Validation of two game experience scales: PENS and GEQ. *International Journal of Human-Computer Studies*, 118. Open access: <https://eprints.qut.edu.au/118426/> (published: <https://doi.org/10.1016/j.ijhcs.2018.05.003>)
- Law, E. L.-C., Brühlmann, F., & Mekler, E. D. (2018). Systematic review and validation of the Game Experience Questionnaire (GEQ). *CHI PLAY 2018*, 257–270. Open access: <https://doi.org/10.1145/3242671.3242683>
- Liu, J., Togelius, J., Pérez-Liébana, D., & Lucas, S. M. (2017). Evolving game skill-depth using general video game AI agents. *IEEE CEC 2017*. Open access: <https://arxiv.org/abs/1703.06275> (published: <https://doi.org/10.1109/CEC.2017.7969583>)
- Nielsen, T. S., Barros, G. A. B., Togelius, J., & Nelson, M. J. (2015). General video game evaluation using relative algorithm performance profiles. *EvoApplications*, LNCS 9028, 369–380. Open access: <https://researcher.itu.dk/ws/files/81828779/Nielsen2015General.pdf> (published: <https://doi.org/10.1007/978-3-319-16549-3_30>)
- Pedersen, C., Togelius, J., & Yannakakis, G. N. (2010). Modeling player experience for content creation. *IEEE TCIAIG*, 2(1), 54–67. Open access: <https://www.um.edu.mt/library/oar/handle/123456789/22957> (published: <https://doi.org/10.1109/TCIAIG.2010.2043950>)
- Roohi, S., Guckelsberger, C., Relas, A., Heiskanen, H., Takatalo, J., & Hämäläinen, P. (2021). Predicting game difficulty and engagement using AI players. *Proc. ACM HCI* 5 (CHI PLAY), 231. Open access: <https://arxiv.org/abs/2107.12061> (published: <https://doi.org/10.1145/3474658>)
- Yannakakis, G. N., & Hallam, J. (2007). Towards optimizing entertainment in computer games. *Applied Artificial Intelligence*, 21(10), 933–971. Open access: <https://doi.org/10.1080/08839510701527580>
