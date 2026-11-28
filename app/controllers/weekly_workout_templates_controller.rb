class WeeklyWorkoutTemplatesController < ApplicationController
  before_action :set_weekday, except: :index

  def index
    @templates = current_user.weekly_workout_templates.index_by(&:weekday)
  end

  def edit
    @template = current_user.weekly_workout_templates.find_by(weekday: @weekday)
    @exercises = @template&.exercise_names&.join("\n")
  end

  def update
    @exercises = params.expect(weekly_workout_template: [ :exercises ])[:exercises].to_s
    names = @exercises.lines.map(&:squish).reject(&:blank?)

    saved = current_user.with_lock do
      @template = current_user.weekly_workout_templates.find_or_initialize_by(weekday: @weekday)
      @template.update(exercise_names: names)
    end

    if saved
      redirect_to weekly_workout_templates_path, notice: "Ficha salva.", status: :see_other
    else
      render :edit, status: :unprocessable_entity
    end
  end

  def destroy
    current_user.with_lock do
      current_user.weekly_workout_templates.find_by(weekday: @weekday)&.destroy!
    end
    redirect_to weekly_workout_templates_path, notice: "Ficha removida.", status: :see_other
  end

  private

  def set_weekday
    @weekday = params[:weekday].to_i
    @weekday_name = WeeklyWorkoutTemplate::WEEKDAYS.fetch(@weekday)
  end
end
