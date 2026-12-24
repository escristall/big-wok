# Speech

Synthetic Mandarin, made offline by `scripts/speech.py` with
[Kokoro-82M v1.1-zh](https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh) (Apache License 2.0),
voice 15, then filtered to sound as if it came through a serving hatch.

**No person has listened to these.** A speech recognizer wrote each clip down again before the
filter was applied, and 20 of 35 came back exactly right. These did not, mostly for want of context, since a
line of one to three syllables is hard for a recognizer too. They are the ones to listen to first:

| Clip | Should say | Recognized as |
|---|---|---|
| table_2, 3, 4, 5, 8 | 二、三、四、五、八号桌 | 二号, 三号, 四号, 午后, 把好 |
| note_no_scallion | 不要葱 | 不要聪颖 |
| say_egg_rice_2 | 蛋炒饭两份 | 干炒饭两份 |
| say_good | 行 | 行啊 |
| say_fine | 好嘞 | 好乐意 |
| say_raw | 没熟吧 | 美属霸爷 |
| say_burnt | 糊了 | 胡乐也 |
| say_waiting | 催菜了 | 摧菜 |
| say_out_again | 又灭了 | 又灭下 |
| say_fire | 火!火! | 活活的 |
| say_closing | 收工了 | 收工了已 |
