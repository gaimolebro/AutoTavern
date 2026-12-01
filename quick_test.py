"""TavernGym 环境自检脚本
跑一局内置机器人八人对局，确认模拟器可用，并打印基本接口信息。
用法: .venv\Scripts\python.exe quick_test.py
"""
import time
import taverngym


def main() -> None:
    print("taverngym 版本模块:", taverngym.__file__)
    print("动作总数:", taverngym.N_ACTIONS if hasattr(taverngym, "N_ACTIONS") else "见 action_name")
    for a in (0, 1, 2, 3, 8, 16):
        try:
            print(f"  动作{a} -> {taverngym.action_name(a)}")
        except Exception as exc:  # 接口变动时不中断整个自检
            print(f"  动作{a} -> 读取失败: {exc}")

    t0 = time.perf_counter()
    game = taverngym.Game(seed=1)
    steps = 0
    while not game.is_over():
        for seat in range(game.num_players):
            if game.needs_action(seat):
                game.step(seat, game.bot_action(seat))
                steps += 1
    dt = time.perf_counter() - t0

    print(f"\n一局完成: 动作数={steps}, 耗时={dt*1000:.1f} ms")
    print("名次:", list(game.placements()))


if __name__ == "__main__":
    main()
