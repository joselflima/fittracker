class FinishWorkout
  def initialize(workout, attributes)
    @workout = workout
    @attributes = attributes
  end

  def call
    @workout.with_lock do
      next if @workout.finished_at?

      @workout.mark_finished(at: Time.current)

      if @workout.running?
        @workout.distance_km = @attributes[:distance_km]
        @workout.run_duration = run_duration
      elsif @workout.lifting_sets.empty?
        @workout.errors.add(:base, "Adicione uma série antes de finalizar.")
        raise ActiveRecord::RecordInvalid, @workout
      end

      @workout.save!
    end
  end

  private

  def run_duration
    minutes_input, seconds_input = @attributes.values_at(:run_minutes, :run_seconds)
    return @workout.elapsed_seconds if minutes_input.blank? && seconds_input.blank?

    minutes = Integer(minutes_input.presence || 0, exception: false)
    seconds = Integer(seconds_input.presence || 0, exception: false)
    return unless minutes && minutes >= 0 && seconds&.between?(0, 59)

    minutes * 60 + seconds
  end
end
