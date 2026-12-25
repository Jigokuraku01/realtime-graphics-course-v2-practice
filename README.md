![Компьютерная графика на Rust, wgpu и WGSL. 15 практик и 3 домашние работы](docs/gallery/cover.png)

<p align="center">
  <a href="#домашние-работы"><strong>Домашние работы</strong></a> ·
  <a href="#практики"><strong>Практики</strong></a> ·
  <a href="#запуск"><strong>Запуск</strong></a>
</p>

Мои решения по [курсу компьютерной графики в реальном времени](https://github.com/lisyarus/realtime-graphics-course-v2-slides/tree/main/pdf). Нажмите на картинку, чтобы посмотреть анимацию, узнать управление и открыть код.

## Домашние работы

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="rust/homework01/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/homework01.png"><img src="docs/gallery/motion/previews/homework01.gif" alt="Планета с кольцами проходит перед Солнцем на фоне звёзд"></picture><br><strong>01 · Планетная система</strong></a><br>
      <sub>Орбиты, кольца и спутники</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/homework02/"><img src="docs/gallery/homework02.jpg" alt="Цветные полотнища и колонны во дворе Sponza"><br><strong>02 · Дворец Sponza</strong></a><br>
      <sub>Два источника света и семь карт теней</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/homework03/"><img src="docs/gallery/homework03.jpg" alt="Зеркальный кролик в свете разноцветных ламп"><br><strong>03 · Зер&shy;кальный кролик</strong></a><br>
      <sub>100 ламп и карта окружения</sub>
    </td>
  </tr>
</table>

## Практики

В [четвёртой практике](rust/practice04/) я вращаю трёх кроликов вокруг разных осей. В [четырнадцатой](rust/practice14/) их уже 1&nbsp;024, и для каждого нужно решить, попадёт ли он в кадр и сколько треугольников на него потратить.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="rust/practice01/"><img src="docs/gallery/practice01.png" alt="Треугольник в чёрно-белую клетку на зелёном фоне"><br><strong>01 · Тре&shy;уголь&shy;ник</strong></a><br>
      <sub>Рисунок по пикселям</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/practice02/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice02.png"><img src="docs/gallery/motion/previews/practice02.gif" alt="Цветной шестиугольник вращается и движется по окружности"></picture><br><strong>02 · Орбита</strong></a><br>
      <sub>Матрицы и градиенты</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/practice03/"><img src="docs/gallery/practice03.png" alt="Пунктирная кривая и её контрольная ломаная"><br><strong>03 · Кривая Безье</strong></a><br>
      <sub>Алгоритм де Кастельжо</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice04/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice04.png"><img src="docs/gallery/motion/previews/practice04.gif" alt="Три кролика одновременно вращаются вокруг осей Z, Y и X"></picture><br><strong>04 · Три оси вращения</strong></a><br>
      <sub>Загрузка OBJ и перспектива</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice05/"><img src="docs/gallery/practice05.png" alt="Корова с цветными полосами на границах mip-уровней"><br><strong>05 · Текстуры</strong></a><br>
      <sub>Mip-уровни и анимация вершин</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice06/"><img src="docs/gallery/practice06.png" alt="Дракон с четырёх ракурсов и разными фильтрами"><br><strong>06 · Фильтры</strong></a><br>
      <sub>Волна, размытие и постери&shy;зация</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice07/"><img src="docs/gallery/practice07.png" alt="Девять моделей Suzanne с разными бликами"><br><strong>07 · Мате&shy;риалы</strong></a><br>
      <sub>Форма и яркость блика</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice08/"><img src="docs/gallery/practice08.png" alt="Тень статуи Будды и карта глубины"><br><strong>08 · Карта теней</strong></a><br>
      <sub>Глубина со стороны света</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice09/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice09.png"><img src="docs/gallery/motion/previews/practice09.gif" alt="Свет обходит чайник по кругу, мягкая тень меняет форму"></picture><br><strong>09 · Мягкие тени</strong></a><br>
      <sub>Variance Shadow Mapping</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice10/"><img src="docs/gallery/practice10.jpg" alt="Отражение деревьев в рельефной металлической сфере"><br><strong>10 · Отра&shy;жения</strong></a><br>
      <sub>Карта нормалей и панорама</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice11/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice11.png"><img src="docs/gallery/motion/previews/practice11.gif" alt="Новые искры поднимаются из фонтана, краснеют и гаснут"></picture><br><strong>11 · Фонтан искр</strong></a><br>
      <sub>Симуляция 256 частиц на GPU</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice12/"><img src="docs/gallery/practice12.png" alt="Клубящееся облако, подсвеченное сбоку"><br><strong>12 · Объёмное облако</strong></a><br>
      <sub>Ray marching в 3D-текстуре</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice13/"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice13.png"><img src="docs/gallery/motion/previews/practice13.gif" alt="Персонаж переходит от хип-хопа к румбе, затем к flair и обратно к хип-хопу"></picture><br><strong>13 · Анимация</strong></a><br>
      <sub>Скелет и смешивание поз</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice14/"><img src="docs/gallery/practice14.jpg" alt="Поле из 32 рядов кроликов"><br><strong>14 · 1&nbsp;024 кролика</strong></a><br>
      <sub>Отсечение и выбор LOD</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice15/"><img src="docs/gallery/practice15.png" alt="Надпись Hello, world! с тонкой белой обводкой"><br><strong>15 · Текст с обводкой</strong></a><br>
      <sub>MSDF и сглаживание краёв</sub>
    </td>
  </tr>
</table>

## Запуск

Эти команды открывают сцену с зеркальным кроликом. Выполните их в корне репозитория.

```sh
cd rust
cargo run -p homework03
```

Щёлкните по окну. Наведите камеру на кролика мышью и подойдите ближе клавишей `W`. Нажмите `Esc`, чтобы освободить курсор.

Замените `homework03` на имя другой работы, например `practice12`, чтобы увидеть облако.

[Установка Rust и все команды →](rust/readme.md)

---

Мои решения находятся в [rust/](rust/). В [cpp/](cpp/) сохранены заготовки [исходного репозитория курса](https://github.com/lisyarus/realtime-graphics-course-v2-practice). На обложке — сетка кролика из [практики 14](rust/practice14/bunny/bunny.gltf).
