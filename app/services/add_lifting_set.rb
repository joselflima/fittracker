class AddLiftingSet
  def initialize(user:, workout_id:, exercise:, reps:, weight:)
    @user = user
    @workout_id = workout_id
    @exercise = exercise
    @reps = reps
    @weight = weight
  end

  def call
    workout = @user.workouts.find(@workout_id)

    workout.with_lock do
      next false if workout.finished_at? || workout.running?
      workout.lifting_sets.build(
        exercise: @exercise,
        reps: @reps,
        weight: @weight
      ).save
    end
  end
end
