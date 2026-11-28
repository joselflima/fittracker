class StartWorkout
  def initialize(user:, kind:)
    @user = user
    @kind = kind
  end

  def call
    @user.with_lock do
      @user.workouts.find_by(finished_at: nil) ||
        create_workout
    end
  end

  private

  def create_workout
    started_at = Time.current
    template = @user.weekly_workout_templates.find_by(weekday: started_at.wday) if @kind == "strength"
    @user.workouts.create!(kind: @kind, started_at: started_at, planned_exercises: template&.exercise_names || [])
  end
end
