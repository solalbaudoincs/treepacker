# Running on Multiple Nodes with SLURM

The solver has been updated to support running on multiple nodes by partitioning the problem set (N=1 to 200).

## Single Node Run
You can still run the solver on a single node as before:
```bash
cargo run --release -- --start-n 1 --end-n 200 --iterations 10000
```

## Multi-Node Run (SLURM)
1.  **Submit the array job**:
    ```bash
    sbatch run_slurm.sh
    ```
    This will start 4 tasks, each solving 50 problems. It will produce files like `submission_0.csv`, `submission_1.csv`, etc.

2.  **Merge the results**:
    Once all tasks are finished, merge the partial CSVs into a final submission:
    ```bash
    cargo run --release -- --merge submission_0.csv submission_1.csv submission_2.csv submission_3.csv --output final_submission.csv
    ```

## Command Line Arguments
- `--start-n`: The first problem size to solve.
- `--end-n`: The last problem size to solve (inclusive).
- `--iterations`: Number of Simulated Annealing iterations per problem.
- `--output`: Path to save the resulting CSV.
- `--merge`: List of CSV files to merge. If provided, the solver will only merge and then exit.
