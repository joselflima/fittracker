require "test_helper"

class RegisterSleepTest < ActiveSupport::TestCase
  setup do
    @user = User.create!(email: "teste@example.com", password: "senha-bem-grande")
  end

  test "saves a sleep entry as 7 hours and 30 minutes and check if it's equal to 450 minutes" do
    freeze_time

    RegisterSleep.new(user: @user, hours: "7", minutes: "30").call

    entry = @user.sleep_entries.find_by!(day: Date.current)
    assert_equal 450, entry.minutes
  end

  test "rejects a sleep entry of 24 hours and 01 minute" do
    assert_no_difference -> { @user.sleep_entries.count } do
      assert_raises(RegisterSleep::InvalidDuration) do
        RegisterSleep.new(user: @user, hours: "24", minutes: "01").call
      end
    end
  end
end
