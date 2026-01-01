#!/bin/bash
#SBATCH --job-name=treepacker
#SBATCH --output=logs/treepacker_%A_%a.out
#SBATCH --error=logs/treepacker_%A_%a.err
#SBATCH --array=0-3
#SBATCH --nodes=1
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=40
#SBATCH --time=04:00:00
#SBATCH --partition=cpu_med
#SBATCH --export=NONE

set -euo pipefail

mkdir -p logs

# If you installed Rust via rustup:
source "$HOME/.cargo/env"

# Ensure Rayon matches Slurm allocation
export RAYON_NUM_THREADS="${SLURM_CPUS_PER_TASK}"

# Chunking
CHUNK_SIZE=50
START_N=$((SLURM_ARRAY_TASK_ID * CHUNK_SIZE + 1))
END_N=$(((SLURM_ARRAY_TASK_ID + 1) * CHUNK_SIZE))

echo "[$(date -Is)] jobid=$SLURM_JOB_ID array=$SLURM_ARRAY_TASK_ID host=$(hostname)"
echo "[$(date -Is)] range: N=$START_N..$END_N  cpus=$SLURM_CPUS_PER_TASK  rayon=$RAYON_NUM_THREADS"

# Optional: show CPU binding/affinity info in logs
echo "[$(date -Is)] SLURM_CPUS_ON_NODE=$SLURM_CPUS_ON_NODE"

# Run with srun (recommended for Slurm-launched programs)
srun --cpu-bind=cores \
     bash -lc 'time cargo run --release -- \
       --start-n '"$START_N"' --end-n '"$END_N"' \
       --output submission_'"$SLURM_ARRAY_TASK_ID"'.csv \
       --iterations 10000'
