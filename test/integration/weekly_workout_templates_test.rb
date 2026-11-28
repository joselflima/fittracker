require "test_helper"

class WeeklyWorkoutTemplatesTest < ActionDispatch::IntegrationTest
  setup do
    @user = User.create!(email: "rotina@example.test", password: "senha-bem-longa")
    @other = User.create!(email: "outra-rotina@example.test", password: "senha-bem-longa")
  end

  test "weekly routine is accessible from workouts and requires login" do
    get "/rotina-semanal"
    assert_redirected_to new_session_path

    login
    travel_to Time.zone.local(2026, 12, 1, 9) do
      get workouts_path
      assert_select "nav[aria-label='Seções de Treinos'] a[href='/workouts'][aria-current='page']", text: "Sessões"
      assert_select "a[href='/rotina-semanal']", text: "Rotina semanal"
      get "/rotina-semanal"
      assert_select "nav[aria-label='Seções de Treinos'] a[href='/rotina-semanal'][aria-current='page']"
      assert_select ".weekly-routine h2", text: /-feira|Sábado|Domingo/, count: 7
      assert_select ".weekly-routine [aria-current='date']", count: 1
      assert_select ".weekly-routine [data-weekday='2'][aria-current='date']", text: /Terça-feira.*Hoje/m
      assert_select "a[href='/rotina-semanal/2/edit'][aria-label='Cadastrar ficha de terça-feira']", text: "Cadastrar ficha"
    end
  end

  test "saves, edits and removes a weekly routine independently for each user" do
    login(@other)
    save_routine(2, "Remada")
    login
    save_routine(2, "  Supino   reto  \r\n\r\nAgachamento\r\n")
    follow_redirect!
    assert_select ".weekly-routine li[data-weekday='2'] ol li", count: 2 do |items|
      assert_equal [ "Supino reto", "Agachamento" ], items.map(&:text)
    end
    refute_includes response.body, "Remada"

    get "/rotina-semanal/2/edit"
    assert_select "textarea[aria-describedby='routine-instructions']", text: /Supino reto\nAgachamento/
    assert_select "button[form='weekly-routine-form'][type='submit']", text: "Salvar ficha"
    assert_select "form[data-turbo-confirm] button", text: "Remover ficha"
    save_routine(2, "Levantamento terra")
    assert_equal [ "Levantamento terra" ], @user.weekly_workout_templates.sole.exercise_names
    delete "/rotina-semanal/2"
    assert_redirected_to "/rotina-semanal"
    assert_empty @user.weekly_workout_templates
    assert_equal [ "Remada" ], @other.weekly_workout_templates.sole.exercise_names
  end

  test "rejects invalid names, duplicate exercises and invalid weekdays" do
    login
    save_routine(2, "Remada")
    [ " \n ", "Supino\n supino ", "A" * 101 ].each do |input|
      patch "/rotina-semanal/2", params: { weekly_workout_template: { exercises: input } }
      assert_response :unprocessable_entity
      assert_select "[role='alert']"
      assert_select "textarea", text: input
      assert_equal [ "Remada" ], @user.weekly_workout_templates.sole.exercise_names
    end

    patch "/rotina-semanal/7", params: { weekly_workout_template: { exercises: "Supino" } }
    assert_response :not_found
  end

  test "applies the routine on the local weekday and only to strength sessions" do
    login(@other)
    save_routine(1, "Remada")
    login
    save_routine(2, "Supino\nAgachamento")

    travel_to Time.utc(2026, 12, 1, 2, 59) do
      workout = start_workout
      assert_empty workout.planned_exercises
      follow_redirect!
      assert_select "h2", text: "Registrar série"
      delete workout_path(workout)
    end

    travel_to Time.utc(2026, 12, 1, 3) do
      run = start_workout(kind: "running")
      assert_empty run.planned_exercises
      delete workout_path(run)
      workout = start_workout
      assert_equal [ "Supino", "Agachamento" ], workout.planned_exercises
      assert_empty workout.lifting_sets
      follow_redirect!
      assert_select ".workout-exercise h2", count: 2 do |headings|
        assert_equal [ "Supino", "Agachamento" ], headings.map(&:text)
      end
      assert_select ".workout-exercise h2 + button", text: "Adicionar série", count: 2
      assert_select "dialog form[action=?]", workout_lifting_sets_path(workout)
      assert_select "dialog[aria-labelledby='lifting-set-dialog-action lifting-set-dialog-title']"
      assert_select "dialog .lifting-set-dialog-actions > button[type='submit'].primary", text: "Salvar série"
      assert_select "dialog .lifting-set-dialog-actions > button[type='button']", text: "Cancelar"
      assert_select "button.primary[disabled]", text: "Finalizar treino"
      assert_select ".timer-compact .digits"
      patch pause_workout_path(workout), headers: { "Accept" => "text/vnd.turbo-stream.html" }
      assert_select "turbo-stream[action='replace'] .timer-compact", text: /Pausado/
      patch finish_workout_path(workout)
      assert_response :unprocessable_entity
      delete workout_path(workout)
    end

    travel_to Time.zone.local(2026, 12, 8, 9) do
      assert_equal [ "Supino", "Agachamento" ], start_workout.planned_exercises
    end
  end

  test "retains the exercises of an open or finished workout and records only submitted sets" do
    login
    save_routine(2, "Supino\nAgachamento")

    travel_to Time.zone.local(2026, 12, 1, 9) do
      workout = start_workout
      save_routine(2, "Remada")
      assert_no_difference -> { @user.workouts.count } do
        assert_equal workout, start_workout
      end
      assert_equal [ "Supino", "Agachamento" ], workout.reload.planned_exercises

      assert_difference -> { workout.lifting_sets.count }, 2 do
        add_set(workout, "supino", 8, 20)
        add_set(workout, "Rosca", 10, 5)
      end
      assert_no_difference -> { workout.lifting_sets.count } do
        add_set(workout, "Agachamento", 0, 40)
      end
      follow_redirect!
      assert_select ".workout-exercise h2", count: 3 do |headings|
        assert_equal [ "Supino", "Agachamento", "Rosca" ], headings.map(&:text)
      end
      assert_select ".workout-exercise", count: 3 do |cards|
        assert_select cards[0], "tbody tr", text: /20 kg/
        assert_select cards[1], "tbody tr", count: 0
        assert_select cards[2], "tbody tr", text: /5 kg/
      end
      assert_equal [ "Remada" ], @user.weekly_workout_templates.sole.exercise_names

      patch finish_workout_path(workout)
      assert_predicate workout.reload, :finished_at?
      follow_redirect!
      assert_select ".workout-exercise h2", count: 3
      assert_select "dialog", count: 0
      assert_equal [ "Remada" ], start_workout.planned_exercises
      assert_equal [ "Supino", "Agachamento" ], workout.reload.planned_exercises
    end
  end

  private

  def login(user = @user)
    post session_path, params: { email: user.email, password: "senha-bem-longa" }
    assert_redirected_to root_path
  end

  def save_routine(weekday, exercises)
    patch "/rotina-semanal/#{weekday}", params: { weekly_workout_template: { exercises: exercises } }
    assert_redirected_to "/rotina-semanal"
  end

  def start_workout(kind: "strength")
    post workouts_path, params: { kind: kind }
    workout = @user.workouts.find_by!(finished_at: nil)
    assert_redirected_to workout_path(workout)
    workout
  end

  def add_set(workout, exercise, reps, weight)
    post workout_lifting_sets_path(workout), params: { lifting_set: { exercise: exercise, reps: reps, weight: weight } }
    assert_redirected_to workout_path(workout)
  end
end
