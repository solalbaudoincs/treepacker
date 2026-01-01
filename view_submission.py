import pandas as pd
import matplotlib.pyplot as plt
from matplotlib.widgets import Slider
from matplotlib.animation import FuncAnimation
from shapely import affinity
from shapely.geometry import Polygon
from shapely.ops import unary_union
import colorsys

import pickle
import os


class ChristmasTree:
    def __init__(self, x, y, angle):
        self.x = x
        self.y = y
        self.angle = angle

        # Standard tree dimensions from the competition
        trunk_w, trunk_h = 0.15, 0.2
        base_w, mid_w, top_w = 0.7, 0.4, 0.25
        tip_y, tier_1_y, tier_2_y, base_y = 0.8, 0.5, 0.25, 0.0
        trunk_bottom_y = -trunk_h

        self.initial_polygon = Polygon(
            [
                (0.0, tip_y),
                (top_w / 2, tier_1_y),
                (top_w / 4, tier_1_y),
                (mid_w / 2, tier_2_y),
                (mid_w / 4, tier_2_y),
                (base_w / 2, base_y),
                (trunk_w / 2, base_y),
                (trunk_w / 2, trunk_bottom_y),
                (-trunk_w / 2, trunk_bottom_y),
                (-trunk_w / 2, base_y),
                (-base_w / 2, base_y),
                (-mid_w / 4, tier_2_y),
                (-mid_w / 2, tier_2_y),
                (-top_w / 4, tier_1_y),
                (-top_w / 2, tier_1_y),
            ]
        )

        rotated = affinity.rotate(self.initial_polygon, self.angle, origin=(0, 0))
        self.polygon = affinity.translate(rotated, xoff=self.x, yoff=self.y)


def load_submission(filepath):
    df = pd.read_csv(filepath)
    # Strip 's' prefix and convert to float
    for col in ["x", "y", "deg"]:
        df[col] = df[col].str.replace("s", "").astype(float)

    # Extract problem number from id (e.g., "001_0" -> 1)
    df["problem"] = df["id"].apply(lambda x: int(x.split("_")[0]))
    return df


def visualize():
    csv_path = "submission.csv"

    try:
        df = load_submission(csv_path)
    except FileNotFoundError:
        print(
            "Error: submission.csv not found in root or santa_2025_rust/. Please run your Rust project first."
        )
        return

    problems = sorted(df["problem"].unique())

    # hash first 10 lines of the csv file
    hsh = hash(pd.util.hash_pandas_object(df.head(10)).sum())
    pickle_dump_path = "submission_cache.pkl"

    pickle_data = (
        pickle.load(open(pickle_dump_path, "rb"))
        if os.path.exists(pickle_dump_path)
        else None
    )
    if pickle_data is not None and pickle_data.get("hash") == hsh:
        problem_scores = pickle_data["problem_scores"]
        total_score = pickle_data["total_score"]
        print("Loaded pre-calculated scores from cache.")
    else:
        # Pre-calculate scores
        problem_scores = {}
        total_score = 0
        print("Calculating scores...")
        for p in problems:
            subset = df[df["problem"] == p]
            polygons = []
            for _, row in subset.iterrows():
                tree = ChristmasTree(row["x"], row["y"], row["deg"])
                polygons.append(tree.polygon)

            if polygons:
                bounds = unary_union(polygons).bounds
                side = max(bounds[2] - bounds[0], bounds[3] - bounds[1])
                score = (side * side) / p
                problem_scores[p] = (side, score)
                total_score += score
        # Cache the scores
        pickle.dump(
            {"hash": hsh, "problem_scores": problem_scores, "total_score": total_score},
            open(pickle_dump_path, "wb"),
        )

    print(f"Total Score: {total_score:.6f}")

    # Use dark theme for the UI
    plt.style.use("dark_background")
    plt.rcParams["axes.facecolor"] = "#0b0b0b"
    plt.rcParams["figure.facecolor"] = "#0b0b0b"
    plt.rcParams["text.color"] = "white"
    plt.rcParams["axes.titlecolor"] = "white"
    plt.rcParams["axes.edgecolor"] = "#333333"
    fig, ax = plt.subplots(figsize=(8, 8))
    fig.patch.set_facecolor("#0b0b0b")
    ax.set_facecolor("#0b0b0b")
    plt.subplots_adjust(bottom=0.22)

    # State for animated background
    bg_state = {"hue": 0.0, "current_problem": problems[0]}

    def get_animated_bg_color(hue):
        """Generate a smooth color based on hue (0-1)"""
        # Use low saturation and low value for a subtle dark background
        r, g, b = colorsys.hsv_to_rgb(hue, 0.4, 0.12)
        return (r, g, b)

    def update_plot(problem_num, bg_color=None):
        ax.clear()

        # Set background color
        if bg_color is None:
            bg_color = get_animated_bg_color(bg_state["hue"])
        ax.set_facecolor(bg_color)
        fig.patch.set_facecolor(bg_color)

        subset = df[df["problem"] == problem_num]
        polygons = []

        for _, row in subset.iterrows():
            tree = ChristmasTree(row["x"], row["y"], row["deg"])
            polygons.append(tree.polygon)
            x, y = tree.polygon.exterior.xy
            # Brighter colors for dark background
            ax.fill(x, y, alpha=0.9, fc="#2ecc71", ec="#145A32", linewidth=0.8)

        if polygons:
            side, score = problem_scores[problem_num]
            bounds = unary_union(polygons).bounds
            minx, miny, maxx, maxy = bounds

            # Center the square
            cx, cy = (minx + maxx) / 2, (miny + maxy) / 2
            ax.set_xlim(cx - side / 2 - 0.5, cx + side / 2 + 0.5)
            ax.set_ylim(cy - side / 2 - 0.5, cy + side / 2 + 0.5)

            # Draw bounding square
            rect = plt.Rectangle(
                (cx - side / 2, cy - side / 2),
                side,
                side,
                fill=False,
                color="#ff6b6b",
                linestyle="--",
                linewidth=2,
            )
            ax.add_patch(rect)
            ax.set_title(
                f"Problem {problem_num}: {len(subset)} Trees\n"
                f"Side: {side:.4f} | Score: {score:.4f} | Total: {total_score:.4f}",
                color="white",
            )

        ax.set_aspect("equal")
        ax.axis("off")
        fig.canvas.draw_idle()

    # Slider for browsing problems
    axes = (0.2, 0.04, 0.6, 0.035)
    ax_slider = plt.axes(axes)
    ax_slider.set_facecolor("#202020")
    slider = Slider(
        ax_slider,
        "Problem",
        problems[0],
        problems[-1],
        valinit=problems[0],
        valstep=1,
        color="#d35400",
    )
    try:
        slider.label.set_color("white")
        slider.valtext.set_color("white")
    except Exception:
        # Some Matplotlib versions may not expose label/valtext immediately
        pass

    def on_slider_change(val):
        bg_state["current_problem"] = int(val)
        update_plot(int(val))

    slider.on_changed(on_slider_change)

    # Animation function for background color
    def animate_background(frame):
        bg_state["hue"] = (bg_state["hue"] + 0.005) % 1.0  # Slow color cycle
        update_plot(bg_state["current_problem"])
        return []

    # Create animation (updates every 100ms)
    FuncAnimation(
        fig, animate_background, interval=100, blit=False, cache_frame_data=False
    )

    # Initial plot
    update_plot(problems[0])

    # Score distribution plot
    fig_score, ax_score = plt.subplots(figsize=(10, 4))
    fig_score.patch.set_facecolor("#0b0b0b")
    ax_score.set_facecolor("#0b0b0b")

    n_values = sorted(problem_scores.keys())
    scores = [problem_scores[n][1] for n in n_values]

    ax_score.plot(
        n_values, scores, marker="o", linestyle="-", color="#2ecc71", markersize=3
    )
    ax_score.set_xlabel("n (Problem Number)", color="white")
    ax_score.set_ylabel("Score", color="white")
    ax_score.set_title(
        f"Score Distribution across n (Total: {total_score:.6f})", color="white"
    )
    ax_score.grid(True, color="#333333", alpha=0.5)
    ax_score.tick_params(colors="white")
    for spine in ax_score.spines.values():
        spine.set_color("#333333")
    plt.tight_layout()

    print("UI Started. Use the slider to browse problems.")
    plt.show()


if __name__ == "__main__":
    visualize()
