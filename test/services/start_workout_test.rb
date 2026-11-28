require "test_helper"

class StartWorkoutTest < ActiveSupport::TestCase
  setup do
    @user = User.create!(email: "inicio@example.test", password: "senha-bem-longa")
  end

  test "starts a workout for the user when their previous workout is finished" do
    freeze_time
    @user.workouts.create!(kind: "strength", started_at: 1.hour.ago, finished_at: 30.minutes.ago)

    workout = nil
    assert_difference -> { @user.workouts.count }, 1 do
      workout = StartWorkout.new(user: @user, kind: "running").call
    end

    assert_equal @user, workout.user
    assert_equal "running", workout.kind
    assert_equal Time.current, workout.started_at
    assert_nil workout.finished_at
  end

  test "returns the open workout without creating another one" do
    open_workout = @user.workouts.create!(kind: "strength", started_at: Time.current)

    assert_no_difference -> { @user.workouts.count } do
      assert_equal open_workout, StartWorkout.new(user: @user, kind: "running").call
    end
  end

  test "raises a validation error when the requested kind is invalid" do
    assert_no_difference -> { @user.workouts.count } do
      assert_raises ActiveRecord::RecordInvalid do
        StartWorkout.new(user: @user, kind: "invalid").call
      end
    end
  end
end
