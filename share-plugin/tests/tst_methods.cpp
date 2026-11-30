#include <QtTest>

#include "methods.h"

class TestMethods : public QObject
{
    Q_OBJECT

private Q_SLOTS:
    void eachEnabledSignalAccountIsAShareMethod()
    {
        const QList<AccountSummary> accounts{
            {21, QStringLiteral("signal"), true, QStringLiteral("Ada")},
            {20, QStringLiteral("telegram"), true, QStringLiteral("Telegram")},
            {22, QStringLiteral("signal"), false, QStringLiteral("Old")},
        };

        const QList<SharingMethodInfo> methods = methodsFor(accounts);

        QCOMPARE(methods.size(), 1);
        QCOMPARE(methods[0].accountId(), quint32(21));
        QCOMPARE(methods[0].displayName(), QStringLiteral("Signal"));
        QCOMPARE(methods[0].subtitle(), QStringLiteral("Ada"));
        QCOMPARE(methods[0].methodId(), QStringLiteral("SignalShare"));
        QCOMPARE(methods[0].shareUIPath(),
                 QStringLiteral("/usr/share/nemo-transferengine/plugins/sharing/SignalShare.qml"));
        QCOMPARE(methods[0].capabilities(), QStringList{QStringLiteral("*")});
        QVERIFY(methods[0].supportsMultipleFiles());
    }
};

QTEST_GUILESS_MAIN(TestMethods)
#include "tst_methods.moc"
