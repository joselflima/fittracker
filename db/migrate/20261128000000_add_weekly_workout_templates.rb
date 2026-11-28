class AddWeeklyWorkoutTemplates < ActiveRecord::Migration[8.1]
  def change
    create_table :weekly_workout_templates do |t|
      t.references :user, null: false, foreign_key: true, index: false
      t.integer :weekday, null: false
      t.json :exercise_names, null: false
      t.timestamps

      t.index [ :user_id, :weekday ], unique: true
    end

    add_column :workouts, :planned_exercises, :json, default: [], null: false
  end
end
