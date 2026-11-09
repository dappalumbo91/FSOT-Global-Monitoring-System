# FSOT stamp board

Updated 2026-11-09T22:55:53Z.
Scored calls written before the measurement: 50.
This board is the diary. The monitor cache was not written.

## Goal

Usable forward calls from the pinned FSOT engine.
Open this file for the score. The loop appends a hit or a miss when a window closes.
Cards already written stay as written. A new quake card uses the USGS 7-day catalog.

## This pull

Action `carry` file `issuance-20261109T204213Z.json`.
wind-grid pulled `2026-11-09  22:51:01 UTC`.
kp pulled `2026-11-09  22:51:38 UTC`.
quakes pulled `2026-11-09  22:55:33 UTC`.

## Counted calls

Counted issuances: 62. Carried pulls: 1791.
Hits 46. Misses 4. Unmeasured 0.
Duplicate cards left out of the score: 43. Misses logged: 4.
A carried pull repeats an open card and does not add a test.
A later card with the same class and place as a card still open is a duplicate.
A hit or a miss is a call this loop wrote before the measurement.

## Kp replay diagnostic

The frozen Kp rule was walked across the measured rows already in the cache.
Those calls were computed after the hours, so this replay is not held-out.
Measured Kp rows 192 from `2026-10-27T00:00:00Z` through `2026-11-09T21:00:00Z`. Maximum Kp 6.0.
Overlapping 3-hour stamps: 67 hits, 86 misses, 39 still open, of 153 resolved.
Among the resolved overlapping stamps, quiet calls 124 and storm calls 29.
Non-overlapping 72-hour steps: 3 hits and 2 misses across 5 windows.

## Series on the clock

The pinned forecast functions take the wind grid, the Kp table, and USGS earthquakes.
A new quake card is built from the 7-day catalog, plus day-feed ids that file does not yet have.
The day feed still scores the card. Wind-hours are the agency look-ahead stored beside a weather card.
The other series stay archived by the monitor and have no forecast function on this pin.

air, alerts, ao, cme, co2, dst, electrons, ensemble, f107, fires, flares, gauges, imf, mag, mjo, nao, ocean-grid, ocean-hours, oni, protons, regions, rtsw, scales, sea-ice, storms, sunspots, vaac, xray

## Still open

- `FCAST-WX-20261109T0318-02` weather through 2026-11-10T03:18:20Z NDBC 40,-20 (atlantic) valve `loading_suction`.
- `FCAST-EQ-20261103T0621-02` earthquake through 2026-11-10T06:21:24Z 193 km ENE of Nagqu, China valve `loading_suction`.
- `FCAST-EQ-20261103T0621-04` earthquake through 2026-11-10T06:21:24Z 8 km E of Lower Lake, CA valve `loading_suction`.
- `FCAST-WX-20261109T0954-01` weather through 2026-11-10T09:54:51Z NDBC -60,80 (southern) valve `loading_suction`.
- `FCAST-WX-20261109T0954-03` weather through 2026-11-10T09:54:51Z NDBC 60,-160 (arctic) valve `loading_suction`.
- `FCAST-WX-20261109T0954-05` weather through 2026-11-10T09:54:51Z NDBC 0,-160 (tropics) valve `steady`.
- `FCAST-WX-20261109T1145-06` weather through 2026-11-10T11:45:13Z NDBC 20,-80 (gulf) valve `steady`.
- `FCAST-WX-20261109T1606-04` weather through 2026-11-10T16:06:11Z NDBC 40,-180 (pacific) valve `loading_suction`.
- `FCAST-WX-20261109T1711-05` weather through 2026-11-10T17:11:25Z NDBC 20,120 (tropics) valve `loading_suction`.
- `FCAST-EQ-20261103T1735-02` earthquake through 2026-11-10T17:35:46Z 52 km WNW of Ninilchik, Alaska valve `loading_suction`.
- `FCAST-EQ-20261103T2309-01` earthquake through 2026-11-10T23:09:39Z 91 km ESE of Kyzyl-Eshme, Kyrgyzstan valve `loading_suction`.
- `FCAST-EQ-20261104T0119-03` earthquake through 2026-11-11T01:19:45Z 3 km SE of Meno, Oklahoma valve `loading_suction`.
- `FCAST-SOL-20261108T0303-01` solar through 2026-11-11T03:03:33Z Earth magnetosphere (planetary Kp) valve `steady`.
- `FCAST-EQ-20261104T0317-04` earthquake through 2026-11-11T03:17:49Z 54 km WNW of Nanwalek, Alaska valve `loading_suction`.
- `FCAST-EQ-20261104T0327-04` earthquake through 2026-11-11T03:27:50Z 31 km SSE of Skwentna, Alaska valve `loading_suction`.
- `FCAST-EQ-20261104T0334-01` earthquake through 2026-11-11T03:34:36Z southeast of Easter Island valve `released`.
- `FCAST-EQ-20261104T0334-02` earthquake through 2026-11-11T03:34:36Z 43 km ESE of Port-Olry, Vanuatu valve `released`.
- `FCAST-EQ-20261104T0334-03` earthquake through 2026-11-11T03:34:36Z 165 km NW of Port-Olry, Vanuatu valve `post_poof_aftershock`.
- `FCAST-EQ-20261104T0334-04` earthquake through 2026-11-11T03:34:36Z 110 km ENE of Barcelona, Philippines valve `released`.
- `FCAST-EQ-20261104T0334-05` earthquake through 2026-11-11T03:34:36Z 58 km SSE of Shima, Japan valve `post_poof_aftershock`.
- `FCAST-EQ-20261104T0334-06` earthquake through 2026-11-11T03:34:36Z 271 km WSW of Tual, Indonesia valve `released`.
- `FCAST-EQ-20261104T0334-07` earthquake through 2026-11-11T03:34:36Z 82 km NE of Kiunga, Papua New Guinea valve `released`.
- `FCAST-EQ-20261104T0334-08` earthquake through 2026-11-11T03:34:36Z 5 km ESE of Asahi, Japan valve `released`.
- `FCAST-EQ-20261104T1533-08` earthquake through 2026-11-11T15:33:32Z 24 km NNW of Rioblanco, Colombia valve `loading_suction`.
- `FCAST-SOL-20261108T1801-01` solar through 2026-11-11T18:01:26Z Earth magnetosphere (planetary Kp) valve `loading_suction`.
- `FCAST-EQ-20261105T0739-07` earthquake through 2026-11-12T07:39:16Z Mid-Indian Ridge valve `loading_suction`.
- `FCAST-EQ-20261105T0809-08` earthquake through 2026-11-12T08:09:19Z 4 km E of La Miel, Panama valve `released`.
- `FCAST-SOL-20261109T0939-01` solar through 2026-11-12T09:39:47Z Earth magnetosphere (planetary Kp) valve `steady`.
- `FCAST-EQ-20261105T1344-07` earthquake through 2026-11-12T13:44:52Z Banda Sea valve `released`.
- `FCAST-EQ-20261105T1740-03` earthquake through 2026-11-12T17:40:18Z Fiji region valve `post_poof_aftershock`.
- `FCAST-EQ-20261106T0746-08` earthquake through 2026-11-13T07:46:51Z Mid-Indian Ridge valve `released`.
- `FCAST-EQ-20261106T1102-02` earthquake through 2026-11-13T11:02:20Z 156 km SE of Hasaki, Japan valve `post_poof_aftershock`.
- `FCAST-EQ-20261107T1626-06` earthquake through 2026-11-14T16:26:44Z 10 km NW of Hamakita, Japan valve `post_poof_aftershock`.
- `FCAST-EQ-20261107T2342-04` earthquake through 2026-11-14T23:42:59Z central Mid-Atlantic Ridge valve `post_poof_aftershock`.
- `FCAST-EQ-20261109T0348-01` earthquake through 2026-11-16T03:48:26Z 27 km SW of Lata, Solomon Islands valve `post_poof_aftershock`.
- `FCAST-EQ-20261109T1019-08` earthquake through 2026-11-16T10:19:57Z 162 km E of Masohi, Indonesia valve `loading_suction`.
- `FCAST-VOLC-20261108T0924-01` volcanic through 2026-11-22T09:24:46Z 22 km W of Volcano, Hawaii valve `loading_suction`.
- `FCAST-VOLC-20261109T2042-01` volcanic through 2026-11-23T20:42:13Z 22 km W of Volcano, Hawaii valve `loading_suction`.

## Open scoring

No open card resolved on this pass.
