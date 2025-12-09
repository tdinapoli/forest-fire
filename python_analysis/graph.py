import matplotlib.pyplot as plt
import numpy as np
import pathlib
import matplotlib.pyplot as plt
import matplotlib.animation as animation
import numpy as np
from matplotlib.colors import ListedColormap, BoundaryNorm


cmap = ListedColormap(["yellow", "white", "green"])
bounds = [-1.5, -0.5, 0.5, 1.5]
norm = BoundaryNorm(bounds, cmap.N)


def parse_linear_forest(linear_forest, arr):
    for i, char in enumerate(linear_forest.strip()):
        if char == ".":
            arr[i] = 0
        elif char == "F":
            arr[i] = -1
        elif char == "T":
            arr[i] = 1
        else:
            raise ValueError("not a valid value")

def read_forest(file, size: int):
    forest_arr = np.zeros(shape=(size, size))
    for i in range(size):
        line = file.readline()
        parse_linear_forest(line, forest_arr[i, :])
    return forest_arr


def yield_forests(path: pathlib.Path, size: int):
    with open(path, 'r') as f:
        for i, line in enumerate(f):
            if line.startswith("_") or line=="\n":
                continue
            else:
                yield read_forest(f, size)

def animate_forest(path: pathlib.Path, size: int):

    # generator of matrices
    frames = yield_forests(path, size)

    fig, ax = plt.subplots()

    # get the first frame (required to initialize)
    first_frame = next(frames)
    im = ax.imshow(first_frame, cmap=cmap, norm=norm, animated=True)
    ax.set_xticks([])
    ax.set_yticks([])

    # update function for FuncAnimation
    def update(frame):
        im.set_array(frame)
        return (im,)

    ani = animation.FuncAnimation(
        fig,
        update,
        frames=frames,    # generator that yields matrices
        interval=100,     # ms between frames
        blit=True
    )

    plt.show()
    # If you want to save:
    ani.save("forest_evolution.mp4", fps=5, dpi=200)


def main():
    path = pathlib.Path('forest_state.log')
    animate_forest(path, size=256)


if __name__ == "__main__":
    main()
            