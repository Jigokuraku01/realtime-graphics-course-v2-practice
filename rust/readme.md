[← Галерея работ](../README.md) · [English](README.en.md)

# Запуск на Rust

[Установите Rust и Cargo](https://rust-lang.org/tools/install/). Если репозиторий уже скачан, откройте терминал в каталоге `rust/` и переходите к запуску. Скачать репозиторий и перейти в каталог можно двумя командами.

```sh
git clone https://github.com/Jigokuraku01/realtime-graphics-course-v2-practice.git
cd realtime-graphics-course-v2-practice/rust
```

## Первый запуск

```sh
cargo run -p practice01
```

В окне появится чёрно-белый треугольник на зелёном фоне. Попробуйте растянуть окно. Треугольник изменит форму, а клетки сохранят размер.

У каждой работы свой пакет в [рабочем пространстве Cargo](Cargo.toml). После `-p` укажите имя его каталога. Модели, текстуры и шейдеры уже лежат рядом с программами.

## Домашние работы

| Сцена | Команда |
| --- | --- |
| [Планетная система](homework01/) | `cargo run -p homework01` |
| [Дворец Sponza](homework02/) | `cargo run -p homework02` |
| [Зеркальный кролик](homework03/) | `cargo run -p homework03` |

## Практики

| Задача | Команда |
| --- | --- |
| [01 · Шахматный треугольник](practice01/) | `cargo run -p practice01` |
| [02 · Шестиугольник на орбите](practice02/) | `cargo run -p practice02` |
| [03 · Кривая Безье](practice03/) | `cargo run -p practice03` |
| [04 · Три оси вращения](practice04/) | `cargo run -p practice04` |
| [05 · Текстуры и движение](practice05/) | `cargo run -p practice05` |
| [06 · Четыре ракурса дракона](practice06/) | `cargo run -p practice06` |
| [07 · Свет и шероховатость](practice07/) | `cargo run -p practice07` |
| [08 · Карта теней](practice08/) | `cargo run -p practice08` |
| [09 · Мягкие тени](practice09/) | `cargo run -p practice09` |
| [10 · Рельеф и отражения](practice10/) | `cargo run -p practice10` |
| [11 · Фонтан искр](practice11/) | `cargo run -p practice11` |
| [12 · Объёмное облако](practice12/) | `cargo run -p practice12` |
| [13 · Скелетная анимация](practice13/) | `cargo run -p practice13` |
| [14 · Уровни детализации](practice14/) | `cargo run -p practice14` |
| [15 · Текст с обводкой в MSDF](practice15/) | `cargo run -p practice15` |

## Сборка и графическое устройство

Команда `cargo build --workspace` собирает все работы без запуска. Для запуска одной сцены с оптимизациями используйте, например, `cargo run --release -p homework02`.

Все программы используют [wgpu_app](wgpu_app/src/lib.rs) для создания окна и настройки графического устройства. Если приложение останавливается на `request_device`, проверьте поддержку `IMMEDIATES` (128 байт), `FLOAT32_FILTERABLE` и `TIMESTAMP_QUERY` на выбранном адаптере. Эти возможности запрашиваются даже для первой практики.
