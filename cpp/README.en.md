[← Gallery](../README.en.md) · [Русский](readme.md)

# Setting up the C++ sample project

## Install the dependencies

### 1. [CMake](https://cmake.org/install/) 3.20 or later

- **Windows** — Download and run a [Windows installer](https://cmake.org/download/), such as [CMake 4.4.3 for x64](https://github.com/Kitware/CMake/releases/download/v4.4.3/cmake-4.4.3-windows-x86_64.msi). Select `Add CMake to current user PATH` so you can run CMake from a terminal.
- **Linux** — Install CMake from your distribution’s repositories, for example with `apt install cmake`.
- **macOS** — Install CMake from a [macOS disk image](https://cmake.org/download/), such as [4.4.3 for macOS 10.10](https://github.com/Kitware/CMake/releases/download/v4.4.3/cmake-4.4.3-macos10.10-universal.dmg), or use [Homebrew](https://brew.sh/) with `brew install cmake`.

### 2. [SDL3](https://www.libsdl.org/)

- **Windows** — Download and extract the **development archive**, such as [SDL 3.4.14 for Visual Studio](https://github.com/libsdl-org/SDL/releases/download/release-3.4.14/SDL3-devel-3.4.14-VC.zip).
- **Linux** — Install the SDL3 **development package** from your distribution’s repositories, for example with `apt install libsdl3-dev`.
- **macOS** — Install SDL3 from the **development disk image**, such as [SDL 3.4.14](https://github.com/libsdl-org/SDL/releases/download/release-3.4.14/SDL3-3.4.14.dmg), or use [Homebrew](https://brew.sh/) with `brew install sdl3`.

### 3. [wgpu-native](https://github.com/gfx-rs/wgpu-native) [v29.0.1.1](https://github.com/gfx-rs/wgpu-native/releases/tag/v29.0.1.1)

- **Windows** — Download the [x86_64 build for Visual Studio](https://github.com/gfx-rs/wgpu-native/releases/download/v29.0.1.1/wgpu-windows-x86_64-msvc-release.zip).
- **Linux** — Download the [x86_64 Linux build](https://github.com/gfx-rs/wgpu-native/releases/download/v29.0.1.1/wgpu-linux-x86_64-release.zip).
- **macOS** — Choose the build for your processor, either [x86_64](https://github.com/gfx-rs/wgpu-native/releases/download/v29.0.1.1/wgpu-macos-x86_64-release.zip) or [aarch64](https://github.com/gfx-rs/wgpu-native/releases/download/v29.0.1.1/wgpu-macos-aarch64-release.zip). You can also use [Homebrew](https://brew.sh/) with `brew version-install wgpu-native@29.0.1.1`.

## Get the course files

Clone the [course repository](https://github.com/lisyarus/realtime-graphics-course-v2-practice.git) into a directory of your choice.

```sh
git clone https://github.com/lisyarus/realtime-graphics-course-v2-practice.git
```

## Build and run `cpp/practice01`

Choose one of the methods below. Replace `<repo>` with the path to your local copy of the repository and the other placeholders with your own paths and generator.

### Windows command line

1. Create a build directory, for example `<repo>/cpp/build`.
2. Open a terminal such as PowerShell, Command Prompt, Git Bash or Cygwin and change to the build directory.
3. Configure the project with CMake.

   ```powershell
   cmake .. -G "<generator>" -DWGPU_NATIVE_ROOT="<wgpu-native path>" -DCMAKE_INSTALL_PREFIX="<SDL3 path>"
   ```

   - `<generator>` is your [CMake generator](https://cmake.org/cmake/help/latest/manual/cmake-generators.7.html). For Visual Studio 2022, use `Visual Studio 17 2022`. See the [full list of Visual Studio generators](https://cmake.org/cmake/help/latest/manual/cmake-generators.7.html#visual-studio-generators) for other versions.
   - `<wgpu-native path>` is the directory where you extracted wgpu-native. It should contain `lib`, `include` and `wgpu-native-meta`.
   - `<SDL3 path>` is the directory where you extracted SDL3. Look for `cmake`, `include`, `lib` and several `.txt` and `.md` files.

   Some terminals handle paths differently. CMake accepts standard Windows paths such as `C:\Users\Me\Projects\...`. Some shells require double quotes.

4. Build the project with `cmake --build .`.
5. Copy `.../lib/x64/SDL3.dll` and `.../lib/wgpu_native.dll` into the directory containing the `practice01` executable. Windows has no equivalent of [RPath](https://en.wikipedia.org/wiki/Rpath), so repeat this step for each lab.
6. Run `practice01`. You should see an empty window, which may be black or pink.

If you chose a Visual Studio generator, you can build and run the project from Visual Studio. Open the solution in the build directory and change the startup project from `ALL_BUILD` to `practice01`.

### Windows with CMake GUI

1. Create the build directory `<repo>/cpp/build`.
2. Launch CMake GUI. It usually comes with CMake.
3. Set `Where is the source code:` to `<repo>/cpp`.
4. Set `Where to build the binaries:` to `<repo>/cpp/build`.
5. Add the path to wgpu-native. Click `Add Entry`, enter `WGPU_NATIVE_ROOT` as the name, select `PATH` as the type and set `Value` to the directory where you extracted wgpu-native.
6. Repeat the previous step for `CMAKE_PREFIX_PATH`, using the SDL3 directory as the value.
7. Click `Configure`, then `Generate`.
8. Follow steps 4–6 under [Windows command line](#windows-command-line) to build the project, copy the DLLs and run the sample.

### Linux and macOS

Open a terminal in `<repo>/cpp`. In the commands below, replace `<wgpu-native path>` with the path to your wgpu-native installation.

```sh
mkdir build && cd build
cmake .. -DWGPU_NATIVE_ROOT='<wgpu-native path>'
cmake --build .
./practice01/practice01
```

You should see an empty window, which may be black or pink.

### CLion on any platform

1. On the welcome screen, choose **Open** and select `<repo>/cpp/CMakeLists.txt`. If prompted, open it as a project file.
2. On Windows, set up a CMake profile with the library paths.
   1. Open `File > Settings > Build, Execution, Deployment > CMake`.
   2. To keep your current profile (usually Debug), click the plus sign above the profile list to create a new one.
   3. Enter `-DWGPU_NATIVE_ROOT="<wgpu-native path>" -DCMAKE_PREFIX_PATH="<SDL3 path>"` in `CMake options`. Use the directories described under [Windows command line](#windows-command-line). CLion selects the generator for you.
   4. Close the settings window.
   5. If you created a profile, select it from the configuration list in the upper right.
3. Choose **Run** or press `F6`. You should see an empty window, which may be black or pink.
