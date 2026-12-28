"""Line-oriented terminal gallery."""

from . import RenderError, render, scenes


def main():
    """Ask for a scene and a size until the user quits, and save each render here.

    Ctrl-C and the end of the input also quit. A failure of the scene list ends the program.
    """
    try:
        options = scenes()
        while True:
            print("RayKit gallery")
            for number, name in enumerate(options, 1):
                print(f"{number:2}  {name}")
            choice = input("Scene number or q to quit > ").strip()
            if choice == "q":
                return
            try:
                index = int(choice)
                if not 1 <= index <= len(options):
                    raise ValueError
                scene = options[index - 1]
                width = int(input("Width [160] > ") or "160")
                height = int(input("Height [90] > ") or "90")
                path = f"{scene}-{width}x{height}.jpg"
                print(f"Rendering {path} ...", flush=True)
                data = render(scene, width, height)
                # Mode x never overwrites an existing file.
                with open(path, "xb") as file:
                    file.write(data)
                print(f"Saved {path}")
            except (ValueError, RenderError, OSError) as exc:
                print(f"Error - {exc}")
    except (KeyboardInterrupt, EOFError):
        return
